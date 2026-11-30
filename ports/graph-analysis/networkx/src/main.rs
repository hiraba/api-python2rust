use axum::{Json, Router, routing::post};
use networkx_components::{Input, connected_components};

async fn handle(Json(input): Json<Input>) -> impl axum::response::IntoResponse {
    Json(connected_components(&input))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = Router::new().route("/connected-components", post(handle));
    let listener = tokio::net::TcpListener::bind(
        std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8018".into()),
    )
    .await?;
    println!("http://{}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
