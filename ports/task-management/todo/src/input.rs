use super::{ApiError, Todo, error};
use axum::{
    body::Body,
    extract::{FromRequest, Multipart, Request},
    http::{StatusCode, header},
};
use serde_json::Value;
use std::error::Error;

const MAX_BODY_BYTES: usize = 2 * 1024 * 1024;

fn bad_request() -> ApiError {
    error(
        StatusCode::BAD_REQUEST,
        "The browser (or proxy) sent a request that this server could not understand.",
    )
}

fn form_task(encoded: &[u8]) -> Option<String> {
    form_urlencoded::parse(encoded)
        .find(|(name, _)| name == "task")
        .map(|(_, value)| value.into_owned())
}

pub(super) async fn read_todo(request: Request) -> Result<Todo, ApiError> {
    // Consume the whole body before accepting a write, including ignored multipart fields.
    let (parts, body) = request.into_parts();
    let body = axum::body::to_bytes(body, MAX_BODY_BYTES)
        .await
        .map_err(|e| {
            if e.source()
                .is_some_and(|cause| cause.is::<http_body_util::LengthLimitError>())
            {
                error(StatusCode::PAYLOAD_TOO_LARGE, "Request body exceeds 2 MiB.")
            } else {
                bad_request()
            }
        })?;
    let query = form_task(parts.uri.query().unwrap_or_default().as_bytes());
    let media = parts
        .headers
        .get(header::CONTENT_TYPE)
        .and_then(|h| h.to_str().ok())
        .unwrap_or_default()
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();

    let task = if media == "application/json"
        || (media.starts_with("application/") && media.ends_with("+json"))
    {
        json_task(&body, query)?
    } else if media == "application/x-www-form-urlencoded" {
        query.or_else(|| form_task(&body))
    } else if media == "multipart/form-data" {
        let request = Request::from_parts(parts, Body::from(body));
        let mut form = Multipart::from_request(request, &())
            .await
            .map_err(|_| bad_request())?;
        let mut task = query;
        while let Some(field) = form.next_field().await.map_err(|_| bad_request())? {
            if task.is_none() && field.name() == Some("task") && field.file_name().is_none() {
                task = Some(field.text().await.map_err(|_| bad_request())?);
            }
        }
        task
    } else {
        query
    };
    Ok(Todo { task })
}

fn json_task(body: &[u8], query: Option<String>) -> Result<Option<String>, ApiError> {
    let payload: Value = serde_json::from_slice(body).map_err(|_| bad_request())?;
    let fields = payload
        .as_object()
        .ok_or_else(|| error(StatusCode::BAD_REQUEST, "Expected a JSON object."))?;
    let value = match fields.get("task") {
        Some(Value::Array(values)) => values.first(),
        other => other,
    };
    Ok(match value {
        None => query,
        Some(Value::Null) => None,
        Some(Value::String(text)) => Some(text.clone()),
        Some(Value::Bool(b)) => Some(if *b { "True" } else { "False" }.into()),
        Some(Value::Number(n)) => Some(n.to_string()),
        _ => {
            return Err(error(
                StatusCode::BAD_REQUEST,
                "Expected a scalar task value.",
            ));
        }
    })
}
