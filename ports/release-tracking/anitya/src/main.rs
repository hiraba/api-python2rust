use axum::{
    Json, Router,
    extract::{RawQuery, State},
    http::StatusCode,
    routing::get,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::HashMap, sync::Arc};

#[derive(Deserialize, Serialize)]
struct Project {
    id: u64,
    name: String,
    ecosystem: String,
    homepage: String,
    backend: String,
    regex: Option<String>,
    version_url: Option<String>,
    version: Option<String>,
    versions: Vec<String>,
    stable_versions: Vec<String>,
    created_on: Option<f64>,
    updated_on: Option<f64>,
}
fn catalog() -> Result<Vec<Project>, Box<dyn std::error::Error>> {
    let data = match std::env::var_os("PROJECTS_FILE") {
        Some(p) => std::fs::read(p)?,
        None => include_bytes!("../sample.json").to_vec(),
    };
    let mut projects: Vec<Project> = serde_json::from_slice(&data)?;
    projects.sort_by(|a, b| (&a.name, &a.ecosystem).cmp(&(&b.name, &b.ecosystem)));
    Ok(projects)
}
type InputError = (StatusCode, Json<Value>);
fn number(
    q: &HashMap<String, String>,
    field: &str,
    default: usize,
    maximum: Option<usize>,
) -> Result<usize, InputError> {
    let Some(value) = q.get(field) else {
        return Ok(default);
    };
    let error = |msg: &str| {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({"message":{(field):msg}})),
        )
    };
    let n = value
        .trim()
        .parse::<i64>()
        .map_err(|_| error("Not a valid integer."))?;
    if n < 1 {
        return Err(error("Value must be greater than or equal to 1."));
    }
    let n = n as usize;
    if maximum.is_some_and(|m| n > m) {
        return Err(error("Value must be less than or equal to 250."));
    }
    Ok(n)
}
async fn list(
    State(projects): State<Arc<Vec<Project>>>,
    RawQuery(query): RawQuery,
) -> Result<Json<Value>, InputError> {
    let mut q = HashMap::new();
    for (k, v) in form_urlencoded::parse(query.as_deref().unwrap_or_default().as_bytes()) {
        q.entry(k.into_owned()).or_insert_with(|| v.into_owned());
    }
    let page = number(&q, "page", 1, None)?;
    let size = number(&q, "items_per_page", 25, Some(250))?;
    let matches = |key: &str, value: &str| {
        q.get(key)
            .is_none_or(|filter| filter.is_empty() || value.eq_ignore_ascii_case(filter))
    };
    let filtered: Vec<_> = projects
        .iter()
        .filter(|p| matches("name", &p.name) && matches("ecosystem", &p.ecosystem))
        .collect();
    let total = filtered.len();
    let start = (page - 1).saturating_mul(size).min(total);
    Ok(Json(
        json!({"page":page,"items_per_page":size,"total_items":total,"items":&filtered[start..(start+size).min(total)]}),
    ))
}
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = Router::new()
        .route("/api/v2/projects/", get(list))
        .with_state(Arc::new(catalog()?));
    let listener = tokio::net::TcpListener::bind(
        std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8009".into()),
    )
    .await?;
    println!("http://{}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
