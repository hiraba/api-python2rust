mod render;

use axum::{
    Json, Router,
    extract::{
        Query, State,
        rejection::{JsonRejection, QueryRejection},
    },
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use qrcodegen::{QrCode, QrCodeEcc};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;
use tokio::sync::Semaphore;

#[derive(Deserialize)]
struct Input {
    text: String,
    size: Option<i32>,
    border: Option<i32>,
    ec: Option<String>,
    fg: Option<String>,
    bg: Option<String>,
    format: Option<String>,
}

#[derive(Clone)]
struct Config {
    max_chars: usize,
    workers: Arc<Semaphore>,
}
type Failure = (StatusCode, Json<Value>);

fn invalid(code: &str, detail: &str) -> Failure {
    (
        StatusCode::UNPROCESSABLE_ENTITY,
        Json(json!({"error":code,"detail":detail})),
    )
}
fn internal() -> Failure {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({"error":"encoding_failed","detail":"Could not render image"})),
    )
}

fn color(value: &str) -> Result<[u8; 3], Failure> {
    if value.len() != 7
        || !value.starts_with('#')
        || !value[1..].bytes().all(|c| c.is_ascii_hexdigit())
    {
        return Err(invalid("invalid_color", "color must be in #RRGGBB form"));
    }
    Ok([1, 3, 5].map(|i| u8::from_str_radix(&value[i..i + 2], 16).expect("validated hex color")))
}

fn generate(input: Input, max_chars: usize) -> Result<Response, Failure> {
    let size = input.size.unwrap_or(8);
    let border = input.border.unwrap_or(4);
    if input.text.is_empty() || !(2..=40).contains(&size) || !(0..=20).contains(&border) {
        return Err(invalid(
            "validation_error",
            "Provide text, size 2..40 and border 0..20",
        ));
    }
    if input.text.chars().count() > max_chars {
        return Err(invalid(
            "text_too_long",
            &format!("text exceeds MAX_TEXT_LEN={max_chars}"),
        ));
    }
    let level = match input
        .ec
        .as_deref()
        .unwrap_or("M")
        .to_ascii_uppercase()
        .as_str()
    {
        "L" => QrCodeEcc::Low,
        "M" => QrCodeEcc::Medium,
        "Q" => QrCodeEcc::Quartile,
        "H" => QrCodeEcc::High,
        _ => return Err(invalid("invalid_ec", "Use L, M, Q or H")),
    };
    let format = input
        .format
        .as_deref()
        .unwrap_or("png")
        .to_ascii_lowercase();
    if !matches!(format.as_str(), "svg" | "png") {
        return Err(invalid("invalid_format", "Use png or svg"));
    }
    let fg = input.fg.as_deref().unwrap_or("#000000");
    let bg = input.bg.as_deref().unwrap_or("#ffffff");
    let [r, g, b] = color(fg)?;
    let [br, bg_green, bb] = color(bg)?;
    let code = QrCode::encode_text(&input.text, level)
        .map_err(|_| invalid("text_too_long", "Payload exceeds QR capacity"))?;
    let (mime, bytes) = if format == "svg" {
        ("image/svg+xml", render::svg(&code, size, border, fg, bg))
    } else {
        (
            "image/png",
            render::png(&code, size, border, [br, bg_green, bb, r, g, b])
                .map_err(|_| internal())?,
        )
    };
    Ok(([(header::CONTENT_TYPE, mime)], bytes).into_response())
}

async fn image(config: Config, input: Input) -> Result<Response, Failure> {
    let permit = config
        .workers
        .acquire_owned()
        .await
        .map_err(|_| internal())?;
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        generate(input, config.max_chars)
    })
    .await
    .map_err(|_| internal())?
}

async fn get_qr(
    State(config): State<Config>,
    query: Result<Query<Input>, QueryRejection>,
) -> Result<Response, Failure> {
    let Query(input) =
        query.map_err(|_| invalid("validation_error", "Invalid query parameters"))?;
    image(config, input).await
}

async fn post_qr(
    State(config): State<Config>,
    body: Result<Json<Input>, JsonRejection>,
) -> Result<Response, Failure> {
    let Json(input) = body.map_err(|_| invalid("validation_error", "Invalid JSON body"))?;
    image(config, input).await
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let max_chars = std::env::var("MAX_TEXT_LEN")
        .unwrap_or_else(|_| "2000".into())
        .parse()?;
    let app = Router::new()
        .route("/qr", get(get_qr).post(post_qr))
        .route(
            "/health",
            get(|| async { Json(json!({"status":"ok","version":"0.1.0"})) }),
        )
        .with_state(Config {
            max_chars,
            workers: Arc::new(Semaphore::new(4)),
        });
    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8003".into());
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("http://{}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
