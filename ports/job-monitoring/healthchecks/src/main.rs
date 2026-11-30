use axum::{
    Json, Router,
    extract::{RawQuery, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::sync::Arc;
use subtle::ConstantTimeEq;

#[derive(Deserialize)]
struct Snapshot {
    checks: Vec<Map<String, Value>>,
}
struct Project {
    key: String,
    checks: Vec<Map<String, Value>>,
}

// Only fields exposed by the v1 read-only serializer may leave the server.
const FIELDS: &[&str] = &[
    "name",
    "slug",
    "tags",
    "desc",
    "grace",
    "n_pings",
    "status",
    "started",
    "last_ping",
    "next_ping",
    "manual_resume",
    "methods",
    "subject",
    "subject_fail",
    "start_kw",
    "success_kw",
    "failure_kw",
    "filter_subject",
    "filter_body",
    "filter_http_body",
    "filter_default_fail",
    "badge_url",
    "last_duration",
    "unique_key",
    "timeout",
    "schedule",
    "tz",
];

fn project() -> Result<Project, Box<dyn std::error::Error>> {
    let key = std::env::var("CHECKS_READ_KEY")
        .map_err(|_| "Set CHECKS_READ_KEY to a 32-character ASCII key")?;
    if key.len() != 32 || !key.is_ascii() || key.trim() != key {
        return Err("CHECKS_READ_KEY must be 32 ASCII characters".into());
    }
    let data = match std::env::var_os("CHECKS_FILE") {
        Some(p) => std::fs::read(p)?,
        None => include_bytes!("../sample.json").to_vec(),
    };
    let mut snapshot: Snapshot = serde_json::from_slice(&data)?;
    for check in &mut snapshot.checks {
        if ["name", "slug", "tags", "unique_key"]
            .iter()
            .any(|field| check.get(*field).and_then(Value::as_str).is_none())
        {
            return Err(
                "Expected a v1 read-only export with name, slug, tags and unique_key".into(),
            );
        }
        check.retain(|field, _| FIELDS.contains(&field.as_str()));
    }
    Ok(Project {
        key,
        checks: snapshot.checks,
    })
}
async fn index(
    State(project): State<Arc<Project>>,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let key = headers
        .get("x-api-key")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("");
    let response = if key.len() != 32 {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error":"missing api key"})),
        )
            .into_response()
    } else if !bool::from(key.as_bytes().ct_eq(project.key.as_bytes())) {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error":"wrong api key"})),
        )
            .into_response()
    } else {
        let mut tags = Vec::new();
        let mut slug = None;
        for (k, v) in form_urlencoded::parse(query.as_deref().unwrap_or_default().as_bytes()) {
            if matches!(k.as_ref(), "tag" | "slug") && v.contains('\0') {
                return StatusCode::BAD_REQUEST.into_response();
            }
            match k.as_ref() {
                "tag" => tags.push(v),
                "slug" => slug = Some(v),
                _ => {}
            }
        }
        let checks: Vec<_> = project
            .checks
            .iter()
            .filter(|check| {
                let field = |k: &str| check.get(k).and_then(Value::as_str).unwrap_or("");
                slug.as_ref()
                    .is_none_or(|s| s.is_empty() || s == field("slug"))
                    && tags.iter().all(|tag| {
                        field("tags")
                            .split(' ')
                            .any(|t| !t.is_empty() && t.trim() == tag)
                    })
            })
            .collect();
        Json(json!({"checks":checks})).into_response()
    };
    ([(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")], response).into_response()
}
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = Router::new()
        .route("/api/v1/checks/", get(index))
        .with_state(Arc::new(project()?));
    let listener = tokio::net::TcpListener::bind(
        std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8007".into()),
    )
    .await?;
    println!("http://{}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
