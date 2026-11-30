use axum::{
    Json, Router,
    extract::{OriginalUri, State},
    http::{HeaderMap, StatusCode, header},
    routing::get,
};
use rusqlite::{Connection, OpenFlags};
use serde::Serialize;
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::Arc};

#[derive(Serialize)]
struct Record {
    id: i64,
    name: String,
}
struct Catalog {
    equipment: Vec<Record>,
    categories: Vec<Record>,
}
fn catalog() -> rusqlite::Result<Catalog> {
    let db = if let Some(path) = std::env::var_os("WGER_DB") {
        Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?
    } else {
        let db = Connection::open_in_memory()?;
        db.execute_batch(
            "CREATE TABLE exercises_equipment(id INTEGER PRIMARY KEY,name TEXT);
            CREATE TABLE exercises_exercisecategory(id INTEGER PRIMARY KEY,name TEXT);
            INSERT INTO exercises_equipment VALUES(1,'Mat'),(2,'Bar'),(3,'Bench');
            INSERT INTO exercises_exercisecategory VALUES(1,'Core'),(2,'Arms');",
        )?;
        db
    };
    let tx = db.unchecked_transaction()?;
    let load = |sql| -> rusqlite::Result<Vec<Record>> {
        tx.prepare(sql)?
            .query_map([], |r| {
                Ok(Record {
                    id: r.get(0)?,
                    name: r.get(1)?,
                })
            })?
            .collect()
    };
    Ok(Catalog {
        equipment: load("SELECT id,name FROM exercises_equipment ORDER BY name,id")?,
        categories: load("SELECT id,name FROM exercises_exercisecategory ORDER BY name,id")?,
    })
}
fn link(
    path: &str,
    host: &str,
    query: &BTreeMap<String, String>,
    limit: usize,
    offset: usize,
) -> String {
    let mut params = query.clone();
    params.insert("limit".into(), limit.to_string());
    if offset == 0 {
        params.remove("offset");
    } else {
        params.insert("offset".into(), offset.to_string());
    }
    let suffix = form_urlencoded::Serializer::new(String::new())
        .extend_pairs(&params)
        .finish();
    format!("http://{host}{path}?{suffix}")
}
async fn list(
    State(catalog): State<Arc<Catalog>>,
    OriginalUri(uri): OriginalUri,
    headers: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    let params: BTreeMap<String, String> =
        form_urlencoded::parse(uri.query().unwrap_or_default().as_bytes())
            .into_owned()
            .collect();
    let rows = if uri.path() == "/api/v2/equipment/" {
        &catalog.equipment
    } else {
        &catalog.categories
    };
    let name = params.get("name").filter(|name| !name.is_empty());
    let rows: Vec<_> = rows
        .iter()
        .filter(|r| name.is_none_or(|n| n == &r.name))
        .collect();
    let limit = params
        .get("limit")
        .and_then(|n| n.parse::<usize>().ok())
        .filter(|&n| n > 0)
        .unwrap_or(20)
        .min(999);
    let offset = params
        .get("offset")
        .and_then(|n| n.parse::<usize>().ok())
        .unwrap_or(0);
    let count = rows.len();
    let end = offset.saturating_add(limit).min(count);
    let host = headers
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .ok_or(StatusCode::BAD_REQUEST)?;
    let next = (end < count).then(|| link(uri.path(), host, &params, limit, end));
    let prev = (offset > 0).then(|| {
        link(
            uri.path(),
            host,
            &params,
            limit,
            offset.saturating_sub(limit),
        )
    });
    Ok(Json(
        json!({"count":count,"next":next,"previous":prev,"results":&rows[offset.min(count)..end]}),
    ))
}
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = Router::new()
        .route("/api/v2/equipment/", get(list))
        .route("/api/v2/exercisecategory/", get(list))
        .with_state(Arc::new(catalog()?));
    let listener = tokio::net::TcpListener::bind(
        std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8008".into()),
    )
    .await?;
    println!("http://{}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
