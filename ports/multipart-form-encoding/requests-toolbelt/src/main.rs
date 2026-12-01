use axum::{Json, Router, http::StatusCode, routing::post};
use serde_json::{Value, json};
use toolbelt_multipart::{Input, multipart_body};

async fn handle(
    Json(input): Json<Input>,
) -> Result<impl axum::response::IntoResponse, (StatusCode, Json<Value>)> {
    multipart_body(&input).map(Json).map_err(|detail| {
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({"error": detail})),
        )
    })
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = Router::new().route("/multipart-body", post(handle));
    let listener = tokio::net::TcpListener::bind(
        std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8208".into()),
    )
    .await?;
    println!("http://{}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
