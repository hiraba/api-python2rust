use axum::{Json, Router, http::StatusCode, routing::post};
use serde_json::{Value, json};
use soundfile_pcm16_bytes::{Input, pcm16_bytes};

async fn handle(
    Json(input): Json<Input>,
) -> Result<impl axum::response::IntoResponse, (StatusCode, Json<Value>)> {
    pcm16_bytes(&input).map(Json).map_err(|detail| {
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({"error": detail})),
        )
    })
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = Router::new().route("/pcm16-bytes", post(handle));
    let listener = tokio::net::TcpListener::bind(
        std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8292".into()),
    )
    .await?;
    println!("http://{}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
