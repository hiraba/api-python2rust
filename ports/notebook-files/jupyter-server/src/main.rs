use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode, header},
    routing::get,
};
use cap_std::{ambient_authority, fs::Dir};
use chrono::{DateTime, SecondsFormat, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    io::{self, Read},
    sync::Arc,
};
use subtle::ConstantTimeEq;

struct Config {
    root: Dir,
    token: String,
}
#[derive(Deserialize, Default)]
struct Options {
    content: Option<String>,
    token: Option<String>,
}
type Error = (StatusCode, Json<Value>);
fn error(code: StatusCode, message: &str) -> Error {
    (
        code,
        Json(json!({"message":message,"reason":code.canonical_reason()})),
    )
}
fn missing() -> Error {
    error(StatusCode::NOT_FOUND, "File or directory does not exist")
}
fn bad_notebook() -> Error {
    error(
        StatusCode::BAD_REQUEST,
        "Expected a valid nbformat 4 notebook",
    )
}
fn timestamp(time: io::Result<cap_std::time::SystemTime>) -> Option<String> {
    time.ok()
        .map(|t| DateTime::<Utc>::from(t.into_std()).to_rfc3339_opts(SecondsFormat::Micros, true))
}
fn join_lines(v: &mut Value) {
    if let Some(lines) = v.as_array()
        && let Some(strings) = lines.iter().map(Value::as_str).collect::<Option<Vec<_>>>()
    {
        *v = strings.concat().into();
    }
}
fn join_bundle(v: &mut Value) {
    if let Some(map) = v.as_object_mut() {
        for (mime, data) in map {
            if mime != "application/json" && !mime.ends_with("+json") {
                join_lines(data);
            }
        }
    }
}
fn notebook(dir: &Dir, path: &str) -> Result<Value, Error> {
    const MAX_BYTES: u64 = 32 * 1024 * 1024;
    let file = dir.open(path).map_err(|_| missing())?;
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| bad_notebook())?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(error(
            StatusCode::PAYLOAD_TOO_LARGE,
            "Notebook exceeds 32 MiB",
        ));
    }
    let mut nb: Value = serde_json::from_slice(&bytes).map_err(|_| bad_notebook())?;
    if nb["nbformat"] != 4 {
        return Err(bad_notebook());
    }
    for cell in nb
        .get_mut("cells")
        .and_then(Value::as_array_mut)
        .ok_or_else(bad_notebook)?
    {
        if let Some(source) = cell.get_mut("source") {
            join_lines(source);
        }
        if let Some(attachments) = cell.get_mut("attachments").and_then(Value::as_object_mut) {
            for data in attachments.values_mut() {
                join_bundle(data);
            }
        }
        if cell["cell_type"] == "code" {
            cell.get_mut("metadata")
                .and_then(Value::as_object_mut)
                .ok_or_else(bad_notebook)?
                .insert("trusted".into(), false.into());
            if let Some(outputs) = cell.get_mut("outputs").and_then(Value::as_array_mut) {
                for output in outputs {
                    if let Some(data) = output.get_mut("data") {
                        join_bundle(data);
                    }
                    if let Some(text) = output.get_mut("text") {
                        join_lines(text);
                    }
                }
            }
        }
    }
    Ok(nb)
}
fn visible(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('.') && !name.contains(['\\', ':'])
}
fn model(root: &Dir, path: &str, content: bool) -> Result<Value, Error> {
    if !path.is_empty() && !path.split('/').all(visible) {
        return Err(missing());
    }
    let relative = if path.is_empty() { "." } else { path };
    let resolved = root.canonicalize(relative).map_err(|_| missing())?;
    if resolved
        .iter()
        .any(|s| s != "." && !s.to_str().is_some_and(visible))
    {
        return Err(missing());
    }
    let meta = root.metadata(relative).map_err(|_| missing())?;
    let directory = meta.is_dir();
    if !directory && !(meta.is_file() && path.ends_with(".ipynb")) {
        return Err(missing());
    }
    let modified = timestamp(meta.modified());
    let mut result = json!({"name":path.rsplit('/').next().unwrap_or(""), "path":path,"type":if directory {"directory"} else {"notebook"},
        "last_modified":modified,"created":timestamp(meta.created()).or(modified),"writable":false,"size":if directory { None } else { Some(meta.len()) },
        "hash":null,"hash_algorithm":null,"format":null,"mimetype":null,"content":null});
    if content {
        let data = if directory {
            let mut children = Vec::new();
            for entry in root.read_dir(relative).map_err(|_| missing())? {
                let entry = entry.map_err(|_| missing())?;
                let Ok(name) = entry.file_name().into_string() else {
                    continue;
                };
                let kind = entry.file_type().map_err(|_| missing())?;
                if !visible(&name)
                    || !(kind.is_dir() || (kind.is_file() && name.ends_with(".ipynb")))
                {
                    continue;
                }
                let child = if path.is_empty() {
                    name
                } else {
                    format!("{path}/{name}")
                };
                children.push(model(root, &child, false)?);
            }
            children.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
            children.into()
        } else {
            notebook(root, path)?
        };
        result["format"] = "json".into();
        result["content"] = data;
    }
    Ok(result)
}
async fn serve(
    cfg: Arc<Config>,
    path: String,
    headers: HeaderMap,
    q: Options,
) -> Result<Json<Value>, Error> {
    let header_token = headers
        .get(header::AUTHORIZATION)
        .and_then(|s| s.to_str().ok())
        .and_then(|s| s.split_once(' '))
        .filter(|(scheme, _)| {
            scheme.eq_ignore_ascii_case("token") || scheme.eq_ignore_ascii_case("bearer")
        })
        .map(|(_, token)| token);
    let token = header_token.or(q.token.as_deref()).unwrap_or("");
    if !bool::from(cfg.token.as_bytes().ct_eq(token.as_bytes())) {
        return Err(error(StatusCode::FORBIDDEN, "Forbidden"));
    }
    let show = match q.content.as_deref() {
        None | Some("1") => true,
        Some("0") => false,
        _ => return Err(error(StatusCode::BAD_REQUEST, "content must be 0 or 1")),
    };
    tokio::task::spawn_blocking(move || model(&cfg.root, path.trim_end_matches('/'), show))
        .await
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Read failed"))?
        .map(Json)
}
async fn root(
    State(cfg): State<Arc<Config>>,
    headers: HeaderMap,
    Query(q): Query<Options>,
) -> Result<Json<Value>, Error> {
    serve(cfg, String::new(), headers, q).await
}
async fn contents(
    State(cfg): State<Arc<Config>>,
    Path(path): Path<String>,
    headers: HeaderMap,
    Query(q): Query<Options>,
) -> Result<Json<Value>, Error> {
    serve(cfg, path, headers, q).await
}
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let token = std::env::var("JUPYTER_TOKEN")
        .ok()
        .filter(|t| !t.trim().is_empty())
        .ok_or("Set a nonempty JUPYTER_TOKEN")?;
    let root_dir = Dir::open_ambient_dir(
        std::env::var_os("NOTEBOOK_ROOT").ok_or("Set NOTEBOOK_ROOT to your notebooks directory")?,
        ambient_authority(),
    )?;
    let app = Router::new()
        .route("/api/contents", get(root))
        .route("/api/contents/", get(root))
        .route("/api/contents/{*path}", get(contents))
        .with_state(Arc::new(Config {
            root: root_dir,
            token,
        }));
    let listener = tokio::net::TcpListener::bind(
        std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8011".into()),
    )
    .await?;
    println!("http://{}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
