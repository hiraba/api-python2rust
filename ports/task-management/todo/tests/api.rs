use axum::{
    Router,
    body::{Body, to_bytes},
    http::{HeaderMap, Request, StatusCode, header},
};
use serde_json::{Value, json};
use std::collections::HashSet;
use tokio::task::JoinSet;
use tower::ServiceExt;

async fn send(
    app: &Router,
    method: &str,
    path: &str,
    media: &str,
    body: impl Into<Body>,
) -> (StatusCode, HeaderMap, Option<Value>) {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .header(header::CONTENT_TYPE, media)
        .body(body.into())
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let (parts, body) = response.into_parts();
    let bytes = to_bytes(body, usize::MAX).await.unwrap();
    let value = if bytes.is_empty() {
        None
    } else {
        assert_eq!(parts.headers[header::CONTENT_TYPE], "application/json");
        Some(serde_json::from_slice(&bytes).unwrap())
    };
    (parts.status, parts.headers, value)
}

const JSON: &str = "application/json";

#[tokio::test]
async fn create_after_delete_preserves_existing_ids_and_returns_location() {
    let app = todo_api::router();
    let (status, _, body) = send(&app, "DELETE", "/todos/todo2", JSON, "").await;
    assert_eq!((status, body), (StatusCode::NO_CONTENT, None));
    let (status, headers, _) = send(&app, "POST", "/todos", JSON, r#"{"task":"new"}"#).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(headers[header::LOCATION], "/todos/todo4");
    let (_, _, body) = send(&app, "GET", "/todos", JSON, "").await;
    assert_eq!(
        body,
        Some(json!({
            "todo1":{"task":"build an API"}, "todo3":{"task":"profit!"}, "todo4":{"task":"new"}
        }))
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn concurrent_posts_preserve_each_task_and_skip_a_reserved_id() {
    let app = todo_api::router();
    let (status, _, _) = send(&app, "PUT", "/todos/todo5", JSON, r#"{"task":"reserved"}"#).await;
    assert_eq!(status, StatusCode::CREATED);
    let mut writes = JoinSet::new();
    for i in 0..32 {
        let app = app.clone();
        writes.spawn(async move {
            let task = json!({"task":format!("job {i}")});
            let (status, headers, result) =
                send(&app, "POST", "/todos", JSON, task.to_string()).await;
            assert_eq!((status, result), (StatusCode::CREATED, Some(task.clone())));
            let location = headers[header::LOCATION].to_str().unwrap();
            let (status, _, value) = send(&app, "GET", location, JSON, "").await;
            assert_eq!((status, value), (StatusCode::OK, Some(task)));
            location.to_owned()
        });
    }
    let mut locations = HashSet::new();
    while let Some(location) = writes.join_next().await {
        assert!(locations.insert(location.unwrap()));
    }
    let (_, _, body) = send(&app, "GET", "/todos", JSON, "").await;
    let all = body.unwrap();
    assert_eq!(all.as_object().unwrap().len(), 36);
    assert_eq!(all["todo5"], json!({"task":"reserved"}));
}

#[tokio::test]
async fn invalid_writes_preserve_the_previous_task() {
    let app = todo_api::router();
    for (media, body) in [
        (JSON, "{"),
        (JSON, "42"),
        (JSON, r#"{"task":{"key":0}}"#),
        ("multipart/form-data", "missing boundary"),
    ] {
        let (status, _, error) = send(&app, "PUT", "/todos/todo1", media, body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(error.unwrap()["message"].is_string());
    }
    let (_, _, value) = send(&app, "GET", "/todos/todo1", JSON, "").await;
    assert_eq!(value, Some(json!({"task":"build an API"})));
}

#[tokio::test]
async fn enforces_body_limit_even_when_query_takes_precedence() {
    let app = todo_api::router();
    let limit = 2 * 1024 * 1024;
    let media = "application/x-www-form-urlencoded";
    let path = "/todos?task=small";
    let (status, _, _) = send(&app, "POST", path, media, "x".repeat(limit)).await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, _, body) = send(&app, "POST", path, media, "x".repeat(limit + 1)).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert!(body.unwrap()["message"].is_string());
    let (_, _, all) = send(&app, "GET", "/todos", JSON, "").await;
    assert_eq!(all.unwrap().as_object().unwrap().len(), 4);
}

#[tokio::test]
async fn json_form_and_query_follow_the_precedence_contract() {
    let app = todo_api::router();
    for (media, data, task) in [
        (
            "application/vnd.todo+json",
            r#"{"task":"本文"}"#,
            Some("本文"),
        ),
        (JSON, "{}", Some("query")),
        (JSON, r#"{"task":[]}"#, Some("query")),
        (JSON, r#"{"task":null}"#, None),
        (
            "application/x-www-form-urlencoded",
            "task=form",
            Some("query"),
        ),
    ] {
        let (status, _, value) = send(&app, "PUT", "/todos/my-id?task=query", media, data).await;
        assert_eq!(
            (status, value),
            (StatusCode::CREATED, Some(json!({"task": task})))
        );
    }
}

#[tokio::test]
async fn routing_errors_and_method_discovery() {
    let app = todo_api::router();
    for (path, methods) in [
        ("/todos", vec!["GET", "HEAD", "POST", "OPTIONS"]),
        (
            "/todos/todo1",
            vec!["GET", "HEAD", "PUT", "DELETE", "OPTIONS"],
        ),
    ] {
        let methods: HashSet<_> = methods.into_iter().collect();
        for (method, expected) in [
            ("PATCH", StatusCode::METHOD_NOT_ALLOWED),
            ("OPTIONS", StatusCode::OK),
        ] {
            let (status, headers, _) = send(&app, method, path, JSON, "").await;
            assert_eq!(status, expected);
            let allowed: HashSet<_> = headers[header::ALLOW]
                .to_str()
                .unwrap()
                .split(',')
                .map(str::trim)
                .collect();
            assert_eq!(allowed, methods);
        }
    }
    let (_, _, body) = send(&app, "HEAD", "/todos", JSON, "").await;
    assert!(body.is_none());
    for path in ["/unknown", "/todos/missing"] {
        let (status, _, error) = send(&app, "GET", path, JSON, "").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(error.unwrap()["message"].is_string());
    }
}
