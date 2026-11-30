use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::get,
};
use base64::{Engine, engine::general_purpose::STANDARD};
use rusqlite::{Connection, OpenFlags, types::ValueRef};
use serde_json::{Map, Value, json};
use std::{collections::HashMap, sync::Arc};

type Fields = Map<String, Value>;
struct Library {
    tracks: Vec<Fields>,
    positions: HashMap<i64, usize>,
    albums: usize,
}

const LIST_FIELDS: &[&str] = &[
    "albumartists",
    "albumartists_credit",
    "albumartists_sort",
    "albumtypes",
    "arrangers",
    "arrangers_ids",
    "artists",
    "artists_credit",
    "artists_ids",
    "artists_sort",
    "composers",
    "composers_ids",
    "genres",
    "lyricists",
    "lyricists_ids",
    "mb_albumartistids",
    "mb_artistids",
    "remixers",
    "remixers_ids",
];

fn value(cell: ValueRef<'_>) -> Value {
    match cell {
        ValueRef::Null => Value::Null,
        ValueRef::Integer(n) => n.into(),
        ValueRef::Real(n) => n.into(),
        ValueRef::Text(b) => String::from_utf8_lossy(b).into_owned().into(),
        ValueRef::Blob(b) => STANDARD.encode(b).into(),
    }
}

fn attributes(db: &Connection, sql: &str) -> rusqlite::Result<HashMap<i64, Fields>> {
    let mut attrs = HashMap::<i64, Fields>::new();
    let mut stmt = db.prepare(sql)?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        attrs
            .entry(row.get(0)?)
            .or_default()
            .insert(row.get(1)?, value(row.get_ref(2)?));
    }
    Ok(attrs)
}

fn file_size(path: ValueRef<'_>) -> u64 {
    let bytes = match path {
        ValueRef::Blob(b) | ValueRef::Text(b) => b,
        _ => return 0,
    };
    #[cfg(unix)]
    let path = {
        use std::os::unix::ffi::OsStrExt;
        std::ffi::OsStr::from_bytes(bytes)
    };
    #[cfg(not(unix))]
    let path = match std::str::from_utf8(bytes) {
        Ok(p) => std::ffi::OsStr::new(p),
        Err(_) => return 0,
    };
    std::fs::metadata(path).map(|s| s.len()).unwrap_or(0)
}

fn library() -> rusqlite::Result<Library> {
    let db = if let Some(path) = std::env::var_os("BEETS_DB") {
        Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?
    } else {
        let db = Connection::open_in_memory()?;
        db.execute_batch("CREATE TABLE albums(id INTEGER PRIMARY KEY,artpath BLOB);
            CREATE TABLE items(id INTEGER PRIMARY KEY,title,artist,artist_sort,album,album_id,disc,track,path BLOB);
            CREATE TABLE item_attributes(entity_id,key,value); CREATE TABLE album_attributes(entity_id,key,value);
            INSERT INTO albums VALUES(1,NULL);
            INSERT INTO items VALUES(1,'Morning','Aster','','Harbor',1,1,1,NULL),(2,'Night','Aster','','Harbor',1,1,2,NULL);")?;
        db
    };
    let tx = db.unchecked_transaction()?;
    let albums = tx.query_row("SELECT count(*) FROM albums", [], |r| r.get(0))?;
    let album_fields = attributes(
        &tx,
        "SELECT id,'artpath',artpath FROM albums UNION ALL SELECT entity_id,key,value FROM album_attributes",
    )?;
    let mut item_fields = attributes(&tx, "SELECT entity_id,key,value FROM item_attributes")?;
    let mut stmt=tx.prepare("SELECT * FROM items ORDER BY coalesce(nullif(artist_sort,''),artist) COLLATE NOCASE,album COLLATE NOCASE,disc,track,id")?;
    let names: Vec<String> = stmt.column_names().into_iter().map(str::to_owned).collect();
    let mut rows = stmt.query([])?;
    let mut tracks = Vec::new();
    let mut positions = HashMap::new();
    while let Some(row) = rows.next()? {
        let id = row.get("id")?;
        let album_id: Option<i64> = row.get("album_id")?;
        let mut fields = album_id
            .and_then(|id| album_fields.get(&id))
            .cloned()
            .unwrap_or_default();
        fields.extend(item_fields.remove(&id).unwrap_or_default());
        for (i, name) in names.iter().enumerate() {
            if name == "path" {
                continue;
            }
            let raw = value(row.get_ref(i)?);
            let field = if LIST_FIELDS.contains(&name.as_str()) {
                let text = raw.as_str().unwrap_or_default();
                let delimiter = if text.contains("\\␀") {
                    "\\␀"
                } else {
                    "; "
                };
                if text.is_empty() {
                    json!([])
                } else {
                    json!(text.split(delimiter).collect::<Vec<_>>())
                }
            } else {
                raw
            };
            fields.insert(name.clone(), field);
        }
        fields.remove("path");
        fields.insert("size".into(), file_size(row.get_ref("path")?).into());
        positions.insert(id, tracks.len());
        tracks.push(fields);
    }
    Ok(Library {
        tracks,
        positions,
        albums,
    })
}
async fn list(State(lib): State<Arc<Library>>) -> Json<Value> {
    Json(json!({"items":lib.tracks}))
}
async fn item(
    State(lib): State<Arc<Library>>,
    Path(id): Path<String>,
) -> Result<Json<Value>, StatusCode> {
    let pos = id
        .parse::<i64>()
        .ok()
        .and_then(|id| lib.positions.get(&id))
        .ok_or(StatusCode::NOT_FOUND)?;
    Ok(Json(json!(&lib.tracks[*pos])))
}
async fn stats(State(lib): State<Arc<Library>>) -> Json<Value> {
    Json(json!({"items":lib.tracks.len(),"albums":lib.albums}))
}
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = Router::new()
        .route("/item/", get(list))
        .route("/item/{id}", get(item))
        .route("/stats", get(stats))
        .with_state(Arc::new(library()?));
    let listener = tokio::net::TcpListener::bind(
        std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8005".into()),
    )
    .await?;
    println!("http://{}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
