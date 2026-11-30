use axum::{Json, Router, routing::post};
use pandas_factorize::{Input, factorize};

async fn handle(Json(input): Json<Input>) -> impl axum::response::IntoResponse {
    Json(factorize(&input))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = Router::new().route("/factorize", post(handle));
    let listener = tokio::net::TcpListener::bind(
        std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8015".into()),
    )
    .await?;
    println!("http://{}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
