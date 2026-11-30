use axum::{
    Router,
    extract::{RawQuery, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use serde::Deserialize;
use std::{collections::HashMap, fmt::Write, sync::Arc};

#[derive(Deserialize)]
struct Config {
    #[serde(default)]
    globals: Globals,
    services: Services,
    layers: Layers,
}
#[derive(Default, Deserialize)]
struct Globals {
    #[serde(default)]
    image: ImageConfig,
}
#[derive(Default, Deserialize)]
struct ImageConfig {
    #[serde(default)]
    formats: HashMap<String, ImageFormat>,
}
#[derive(Deserialize)]
struct ImageFormat {
    format: Option<String>,
}
#[derive(Deserialize)]
struct Services {
    wms: Wms,
}
#[derive(Deserialize)]
struct Wms {
    md: Metadata,
    image_formats: Option<Vec<String>>,
    #[serde(default)]
    srs: Vec<String>,
}
#[derive(Deserialize)]
struct Metadata {
    title: String,
    #[serde(rename = "abstract", default)]
    summary: String,
    online_resource: Option<String>,
}
#[derive(Deserialize)]
#[serde(untagged)]
enum Layers {
    List(Vec<Layer>),
    Root(Layer),
}
#[derive(Deserialize)]
struct Layer {
    name: Option<String>,
    title: String,
    #[serde(default)]
    layers: Vec<Layer>,
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
fn layer_xml(xml: &mut String, layer: &Layer, srs: &[String]) {
    xml.push_str("<Layer>");
    if let Some(name) = &layer.name {
        write!(xml, "<Name>{}</Name>", escape(name)).unwrap();
    }
    write!(xml, "<Title>{}</Title>", escape(&layer.title)).unwrap();
    for code in srs {
        write!(xml, "<SRS>{}</SRS>", escape(code)).unwrap();
    }
    for child in &layer.layers {
        layer_xml(xml, child, &[]);
    }
    xml.push_str("</Layer>");
}
fn resource(url: &str) -> String {
    format!(
        "<OnlineResource xmlns:xlink=\"http://www.w3.org/1999/xlink\" xlink:type=\"simple\" xlink:href=\"{}\"/>",
        escape(url)
    )
}
fn capabilities(cfg: &Config, url: &str) -> String {
    let wms = &cfg.services.wms;
    let title = escape(&wms.md.title);
    let online = resource(wms.md.online_resource.as_deref().unwrap_or(url));
    let endpoint = resource(url);
    let mut xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><WMT_MS_Capabilities version=\"1.1.1\"><Service><Name>OGC:WMS</Name><Title>{title}</Title><Abstract>{}</Abstract>{online}</Service><Capability><Request>",
        escape(&wms.md.summary)
    );
    let defaults = [
        "image/png",
        "image/jpeg",
        "image/gif",
        "image/GeoTIFF",
        "image/tiff",
    ];
    let formats: Vec<&str> = match &wms.image_formats {
        Some(names) => names
            .iter()
            .map(|name| {
                cfg.globals
                    .image
                    .formats
                    .get(name)
                    .and_then(|item| item.format.as_deref())
                    .unwrap_or(name)
            })
            .collect(),
        None => defaults.to_vec(),
    };
    for (name, types) in [
        ("GetCapabilities", vec!["application/vnd.ogc.wms_xml"]),
        ("GetMap", formats),
    ] {
        write!(xml, "<{name}>").unwrap();
        for mime in types {
            write!(xml, "<Format>{}</Format>", escape(mime)).unwrap();
        }
        write!(
            xml,
            "<DCPType><HTTP><Get>{endpoint}</Get></HTTP></DCPType></{name}>"
        )
        .unwrap();
    }
    xml.push_str("</Request><Exception><Format>application/vnd.ogc.se_xml</Format></Exception>");
    match &cfg.layers {
        Layers::Root(layer) => layer_xml(&mut xml, layer, &wms.srs),
        Layers::List(layers) => {
            write!(xml, "<Layer><Title>{title}</Title>").unwrap();
            for code in &wms.srs {
                write!(xml, "<SRS>{}</SRS>", escape(code)).unwrap();
            }
            for layer in layers {
                layer_xml(&mut xml, layer, &[]);
            }
            xml.push_str("</Layer>");
        }
    }
    xml.push_str("</Capability></WMT_MS_Capabilities>");
    xml
}
fn exception(message: &str) -> Response {
    let body = format!(
        r#"<?xml version="1.0"?><ServiceExceptionReport version="1.1.1"><ServiceException>{}</ServiceException></ServiceExceptionReport>"#,
        escape(message)
    );
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        [(header::CONTENT_TYPE, "application/vnd.ogc.se_xml")],
        body,
    )
        .into_response()
}
async fn serve(
    State(cfg): State<Arc<Config>>,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let params: std::collections::HashMap<_, _> =
        form_urlencoded::parse(query.as_deref().unwrap_or_default().as_bytes())
            .map(|(k, v)| (k.to_ascii_lowercase(), v))
            .collect();
    let param = |k: &str| params.get(k).map(|v| v.as_ref()).unwrap_or("");
    if !param("request").eq_ignore_ascii_case("GetCapabilities") {
        return exception(&format!(
            "unknown WMS request type '{}'",
            param("request").to_lowercase()
        ));
    }
    if !matches!(param("version"), "" | "1.1.1")
        || (!param("service").is_empty() && !param("service").eq_ignore_ascii_case("WMS"))
    {
        return exception("expected WMS version 1.1.1");
    }
    let Some(host) = headers.get(header::HOST).and_then(|s| s.to_str().ok()) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    (
        [(header::CONTENT_TYPE, "application/vnd.ogc.wms_xml")],
        capabilities(&cfg, &format!("http://{host}/service?")),
    )
        .into_response()
}
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data = match std::env::var_os("MAPPROXY_CONFIG") {
        Some(path) => std::fs::read(path)?,
        None => include_bytes!("../demo.yaml").to_vec(),
    };
    let cfg: Config = serde_yaml_ng::from_slice(&data)?;
    let app = Router::new()
        .route("/service", get(serve))
        .with_state(Arc::new(cfg));
    let listener = tokio::net::TcpListener::bind(
        std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8013".into()),
    )
    .await?;
    println!("http://{}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
