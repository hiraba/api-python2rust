use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
};
use base64::{Engine, engine::general_purpose::STANDARD};
use rusqlite::{Connection, OpenFlags, types::ValueRef};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::sync::{Arc, Mutex};

type Database = Arc<Mutex<Connection>>;
type ApiError = (StatusCode, Json<Value>);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Options {
    _shape: String,
    _size: Option<usize>,
}

fn error(status: StatusCode, message: &str) -> ApiError {
    (status, Json(json!({"error": message})))
}

fn database_error(e: rusqlite::Error) -> ApiError {
    eprintln!("SQLite: {e}");
    error(StatusCode::INTERNAL_SERVER_ERROR, "Could not read database")
}

fn identifier(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

fn json_value(cell: ValueRef<'_>) -> Value {
    match cell {
        ValueRef::Null => Value::Null,
        ValueRef::Integer(n) => n.into(),
        ValueRef::Real(n) => n.into(),
        ValueRef::Text(bytes) => String::from_utf8_lossy(bytes).into_owned().into(),
        ValueRef::Blob(bytes) => match std::str::from_utf8(bytes) {
            Ok(text) => text.into(),
            Err(_) => json!({"$base64": true, "encoded": STANDARD.encode(bytes)}),
        },
    }
}

fn read_table(
    conn: &Connection,
    table: &str,
    shape: &str,
    size: usize,
) -> Result<Json<Value>, ApiError> {
    let exists: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_list WHERE schema='main' AND type='table' AND name=?1 AND name NOT GLOB 'sqlite_*')",
        [table], |r| r.get(0)
    ).map_err(database_error)?;
    if !exists {
        return Err(error(StatusCode::NOT_FOUND, "Table not found"));
    }
    let mut keys = conn
        .prepare("SELECT name FROM pragma_table_info(?1) WHERE pk > 0 ORDER BY pk")
        .map_err(database_error)?;
    let keys = keys
        .query_map([table], |r| r.get::<_, String>(0))
        .map_err(database_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(database_error)?;
    let (projection, order) = if keys.is_empty() {
        ("rowid, *", "rowid".to_owned())
    } else {
        (
            "*",
            keys.iter()
                .map(|key| identifier(key))
                .collect::<Vec<_>>()
                .join(", "),
        )
    };
    let sql = format!(
        "SELECT {projection} FROM main.{} ORDER BY {order} LIMIT ?1",
        identifier(table)
    );
    let mut statement = conn.prepare(&sql).map_err(database_error)?;
    let names: Vec<String> = statement
        .column_names()
        .into_iter()
        .map(str::to_owned)
        .collect();
    let rows = statement
        .query_map([size as i64], |row| {
            if shape == "arrayfirst" {
                return Ok(json_value(row.get_ref(0)?));
            }
            let mut obj = Map::new();
            for (index, name) in names.iter().enumerate() {
                obj.insert(name.clone(), json_value(row.get_ref(index)?));
            }
            Ok(Value::Object(obj))
        })
        .map_err(database_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(database_error)?;
    Ok(Json(Value::Array(rows)))
}

async fn table(
    State(db): State<Database>,
    Path(file): Path<String>,
    Query(options): Query<Options>,
) -> Result<Json<Value>, ApiError> {
    let name = file
        .strip_suffix(".json")
        .ok_or_else(|| error(StatusCode::NOT_FOUND, "Expected a .json path"))?
        .to_owned();
    let size = options._size.unwrap_or(100);
    if !matches!(options._shape.as_str(), "array" | "arrayfirst") || !(1..=1000).contains(&size) {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "Use _shape=array or arrayfirst and _size=1..1000",
        ));
    }
    tokio::task::spawn_blocking(move || {
        let conn = db
            .lock()
            .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Database unavailable"))?;
        read_table(&conn, &name, &options._shape, size)
    })
    .await
    .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Read interrupted"))?
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let conn = match std::env::var_os("DATABASE_PATH") {
        Some(path) => Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?,
        None => {
            let conn = Connection::open_in_memory()?;
            conn.execute_batch(
                "CREATE TABLE books (id INTEGER PRIMARY KEY, title TEXT);
                INSERT INTO books VALUES (1, 'Rust'), (2, 'Python');",
            )?;
            conn
        }
    };
    let app = Router::new()
        .route("/data/{file}", get(table))
        .with_state(Arc::new(Mutex::new(conn)));
    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8002".into());
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("http://{}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
