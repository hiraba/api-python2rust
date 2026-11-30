//! HTTP interface for the Flask-RESTful ToDo example port.

mod input;

use axum::{
    Json, Router,
    extract::{Path, Request, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use serde::Serialize;
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::Arc};
use tokio::sync::RwLock;

#[derive(Clone, Serialize)]
struct Todo {
    task: Option<String>,
}

type Todos = Arc<RwLock<BTreeMap<String, Todo>>>;
type ApiError = (StatusCode, Json<Value>);

fn error(status: StatusCode, message: &str) -> ApiError {
    (status, Json(json!({ "message": message })))
}

fn missing(id: &str) -> ApiError {
    error(StatusCode::NOT_FOUND, &format!("Todo {id} doesn't exist"))
}

async fn list(State(todos): State<Todos>) -> Response {
    Json(&*todos.read().await).into_response()
}

async fn fetch(State(todos): State<Todos>, Path(id): Path<String>) -> Result<Json<Todo>, ApiError> {
    todos
        .read()
        .await
        .get(&id)
        .cloned()
        .map(Json)
        .ok_or_else(|| missing(&id))
}

async fn create(
    State(todos): State<Todos>,
    request: Request,
) -> Result<impl IntoResponse, ApiError> {
    let todo = input::read_todo(request).await?;
    let mut todos = todos.write().await;
    // Keep the upstream candidate when available. A PUT or DELETE can cause a collision.
    let mut number = todos.len() + 1;
    let id = loop {
        let id = format!("todo{number}");
        if !todos.contains_key(&id) {
            break id;
        }
        number += 1;
    };
    let location = format!("/todos/{id}");
    todos.insert(id, todo.clone());
    Ok((
        StatusCode::CREATED,
        [(header::LOCATION, location)],
        Json(todo),
    ))
}

async fn put(
    State(todos): State<Todos>,
    Path(id): Path<String>,
    request: Request,
) -> Result<impl IntoResponse, ApiError> {
    let todo = input::read_todo(request).await?;
    todos.write().await.insert(id, todo.clone());
    Ok((StatusCode::CREATED, Json(todo)))
}

async fn delete(
    State(todos): State<Todos>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    todos
        .write()
        .await
        .remove(&id)
        .map(|_| StatusCode::NO_CONTENT)
        .ok_or_else(|| missing(&id))
}

/// Build an isolated in-memory ToDo API seeded with the three upstream examples.
pub fn router() -> Router {
    let initial = ["build an API", "?????", "profit!"]
        .into_iter()
        .enumerate()
        .map(|(i, text)| {
            (
                format!("todo{}", i + 1),
                Todo {
                    task: Some(text.into()),
                },
            )
        })
        .collect();
    Router::new()
        .route(
            "/todos",
            get(list)
                .post(create)
                .options(|| async { [(header::ALLOW, "GET, HEAD, POST, OPTIONS")] }),
        )
        .route(
            "/todos/{id}",
            get(fetch)
                .put(put)
                .delete(delete)
                .options(|| async { [(header::ALLOW, "GET, HEAD, PUT, DELETE, OPTIONS")] }),
        )
        .method_not_allowed_fallback(|| async {
            error(
                StatusCode::METHOD_NOT_ALLOWED,
                "The method is not allowed for the requested URL.",
            )
        })
        .fallback(|| async { error(StatusCode::NOT_FOUND, "Route not found.") })
        .with_state(Arc::new(RwLock::new(initial)))
}
