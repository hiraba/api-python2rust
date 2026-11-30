use axum::{
    Router,
    body::Bytes,
    extract::{DefaultBodyLimit, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::post,
};
use pillow_orientation::{Operation, transform_png};
use std::sync::Arc;
use tokio::sync::Semaphore;
async fn handle(slots: Arc<Semaphore>, headers: HeaderMap, body: Bytes, op: Operation) -> Response {
    if headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(';').next())
        != Some("image/png")
    {
        return (StatusCode::UNSUPPORTED_MEDIA_TYPE, "Expected image/png").into_response();
    }
    let Ok(permit) = slots.try_acquire_owned() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    match tokio::task::spawn_blocking(move || {
        let _permit = permit;
        transform_png(&body, op)
    })
    .await
    {
        Ok(Ok(data)) => ([(header::CONTENT_TYPE, "image/png")], data).into_response(),
        Ok(Err(msg)) => (StatusCode::UNPROCESSABLE_ENTITY, msg).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = Router::new()
        .route(
            "/mirror",
            post(|State(s), h, b| handle(s, h, b, Operation::Mirror)),
        )
        .route(
            "/flip",
            post(|State(s), h, b| handle(s, h, b, Operation::Flip)),
        )
        .layer(DefaultBodyLimit::max(4 * 1024 * 1024))
        .with_state(Arc::new(Semaphore::new(2)));
    let listener = tokio::net::TcpListener::bind(
        std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8019".into()),
    )
    .await?;
    println!("http://{}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
