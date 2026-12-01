use axum::{Json, Router, http::StatusCode, routing::post};
use botocore_tree_hash::{Input, tree_hash};
use serde_json::{Value, json};

async fn handle(
    Json(input): Json<Input>,
) -> Result<impl axum::response::IntoResponse, (StatusCode, Json<Value>)> {
    tree_hash(&input).map(Json).map_err(|detail| {
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({"error": detail})),
        )
    })
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = Router::new().route("/tree-hash", post(handle));
    let listener = tokio::net::TcpListener::bind(
        std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8250".into()),
    )
    .await?;
    println!("http://{}", listener.local_addr()?);
    axum::serve(
        listener,
        app.layer(axum::extract::DefaultBodyLimit::max(10 << 20)),
    )
    .await?;
    Ok(())
}
