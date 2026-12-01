use axum::response::IntoResponse;
use axum::{Json, Router, http::StatusCode, routing::post};
use serde_json::{Value, json};
use tinydb_field_search::{Input, search_field};

async fn handle(
    Json(input): Json<Input>,
) -> Result<impl axum::response::IntoResponse, (StatusCode, Json<Value>)> {
    search_field(&input)
        .map(|result| Json(result).into_response())
        .map_err(|detail| {
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({"error": detail})),
            )
        })
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = Router::new().route("/search-field", post(handle));
    let listener = tokio::net::TcpListener::bind(
        std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8153".into()),
    )
    .await?;
    println!("http://{}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
