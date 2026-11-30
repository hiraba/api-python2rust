use axum::{
    Router,
    extract::{Path, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use cap_std::{ambient_authority, fs::Dir};
use sha2::{Digest, Sha256};
use std::{io::Read, sync::Arc};
fn visible(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('.') && !name.contains(['/', '\\', ':'])
}
fn event(root: &Dir, collection: &str, name: &str) -> Result<Response, StatusCode> {
    if !visible(collection) || !visible(name) || !name.ends_with(".ics") {
        return Err(StatusCode::NOT_FOUND);
    }
    if !root.symlink_metadata(collection).is_ok_and(|m| m.is_dir()) {
        return Err(StatusCode::NOT_FOUND);
    }
    let dir = root
        .open_dir(collection)
        .map_err(|_| StatusCode::NOT_FOUND)?;
    if !dir.symlink_metadata(name).is_ok_and(|m| m.is_file()) {
        return Err(StatusCode::NOT_FOUND);
    }
    let file = dir.open(name).map_err(|_| StatusCode::NOT_FOUND)?;
    let modified = file.metadata().and_then(|m| m.modified()).ok();
    const MAX_BYTES: u64 = 16 * 1024 * 1024;
    let mut text = String::new();
    file.take(MAX_BYTES + 1)
        .read_to_string(&mut text)
        .map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
    if text.len() as u64 > MAX_BYTES {
        return Err(StatusCode::PAYLOAD_TOO_LARGE);
    }
    if text.lines().next() != Some("BEGIN:VCALENDAR")
        || text.lines().last() != Some("END:VCALENDAR")
    {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let mut body = String::with_capacity(text.len());
    for line in text.lines() {
        body.push_str(line);
        body.push_str("\r\n");
    }
    let etag = format!("\"{:x}\"", Sha256::digest(body.as_bytes()));
    let mut response = (
        [
            (
                header::CONTENT_TYPE,
                "text/calendar; charset=utf-8".to_owned(),
            ),
            (header::ETAG, etag),
        ],
        body,
    )
        .into_response();
    if let Some(time) = modified {
        response.headers_mut().insert(
            header::LAST_MODIFIED,
            httpdate::fmt_http_date(time.into_std())
                .parse()
                .expect("HTTP date"),
        );
    }
    Ok(response)
}
async fn get_event(
    State(root): State<Arc<Dir>>,
    Path((collection, name)): Path<(String, String)>,
) -> Result<Response, StatusCode> {
    tokio::task::spawn_blocking(move || event(&root, &collection, &name))
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
}
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Dir::open_ambient_dir(
        std::env::var_os("CALENDAR_ROOT")
            .ok_or("Set CALENDAR_ROOT to a directory of exported calendars")?,
        ambient_authority(),
    )?;
    let app = Router::new()
        .route("/{collection}/{name}", get(get_event))
        .with_state(Arc::new(root));
    let listener = tokio::net::TcpListener::bind(
        std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8012".into()),
    )
    .await?;
    println!("http://{}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
