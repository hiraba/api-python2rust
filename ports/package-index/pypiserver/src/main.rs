use axum::{
    Router,
    body::Body,
    extract::{Path, State},
    http::{StatusCode, header},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use cap_std::{ambient_authority, fs::Dir};
use pep440_rs::Version;
use percent_encoding::{AsciiSet, CONTROLS, utf8_percent_encode};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashSet},
    io,
    path::PathBuf,
    sync::Arc,
};
use tokio_util::io::ReaderStream;

const PATH_ESCAPE: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'%')
    .add(b'?')
    .add(b'<')
    .add(b'>')
    .add(b'`');
struct Artifact {
    version: Version,
    filename: String,
    relative: String,
    hash: String,
}
struct Index {
    root: Dir,
    projects: BTreeMap<String, Vec<Artifact>>,
    downloads: HashSet<String>,
}

fn normalize(s: &str) -> Option<String> {
    if !s.starts_with(|c: char| c.is_ascii_alphanumeric())
        || !s.ends_with(|c: char| c.is_ascii_alphanumeric())
    {
        return None;
    }
    let mut key = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            key.push(c.to_ascii_lowercase());
        } else if matches!(c, '-' | '_' | '.') {
            if !key.ends_with('-') {
                key.push('-');
            }
        } else {
            return None;
        }
    }
    Some(key)
}
fn distribution(filename: &str) -> Option<(String, Version)> {
    let (name, version) = if let Some(wheel) = filename.strip_suffix(".whl") {
        let fields: Vec<_> = wheel.split('-').collect();
        if !(5..=6).contains(&fields.len()) {
            return None;
        }
        (fields[0], fields[1])
    } else {
        [".tar.gz", ".tar.bz2", ".tar.xz", ".zip"]
            .iter()
            .find_map(|ext| filename.strip_suffix(ext))?
            .rsplit_once('-')?
    };
    Some((normalize(name)?, version.parse().ok()?))
}
impl Index {
    fn scan(root: Dir) -> io::Result<Self> {
        let mut projects = BTreeMap::<String, Vec<Artifact>>::new();
        let mut downloads = HashSet::new();
        let mut pending = vec![PathBuf::from(".")];
        while let Some(directory) = pending.pop() {
            for entry in root.read_dir(&directory)? {
                let entry = entry?;
                let Ok(filename) = entry.file_name().into_string() else {
                    continue;
                };
                if filename.starts_with('.') || filename.contains('\\') {
                    continue;
                }
                let relative = if directory == std::path::Path::new(".") {
                    PathBuf::from(&filename)
                } else {
                    directory.join(&filename)
                };
                let kind = entry.file_type()?;
                if kind.is_dir() {
                    pending.push(relative);
                    continue;
                }
                if !kind.is_file() {
                    continue;
                }
                let Some((key, version)) = distribution(&filename) else {
                    continue;
                };
                let mut digest = Sha256::new();
                io::copy(&mut root.open(&relative)?, &mut digest)?;
                let relative = relative
                    .iter()
                    .map(|s| s.to_str().expect("UTF-8 components"))
                    .collect::<Vec<_>>()
                    .join("/");
                downloads.insert(relative.clone());
                projects.entry(key).or_default().push(Artifact {
                    version,
                    filename,
                    relative,
                    hash: format!("{:x}", digest.finalize()),
                });
            }
        }
        for artifacts in projects.values_mut() {
            artifacts.sort_by(|a, b| (&a.version, &a.relative).cmp(&(&b.version, &b.relative)));
        }
        Ok(Self {
            root,
            projects,
            downloads,
        })
    }
}
fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn page(title: &str, links: String) -> Html<String> {
    Html(format!(
        "<!doctype html><html lang=\"en\"><meta charset=\"utf-8\"><title>{title}</title><h1>{title}</h1>{links}</html>"
    ))
}
async fn index(State(index): State<Arc<Index>>) -> Html<String> {
    page(
        "Simple Index",
        index
            .projects
            .keys()
            .map(|name| format!("<a href=\"{name}/\">{name}</a><br>\n"))
            .collect(),
    )
}
fn redirect(location: String) -> Response {
    (
        StatusCode::MOVED_PERMANENTLY,
        [(header::LOCATION, location)],
    )
        .into_response()
}
async fn project(State(index): State<Arc<Index>>, Path(name): Path<String>) -> Response {
    let Some(key) = normalize(&name) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if key != name {
        return redirect(format!("/simple/{key}/"));
    }
    let Some(files) = index.projects.get(&key) else {
        return (StatusCode::NOT_FOUND, page("Not Found", String::new())).into_response();
    };
    let links = files
        .iter()
        .map(|f| {
            let href = escape(&utf8_percent_encode(&f.relative, PATH_ESCAPE).to_string());
            format!(
                "<a href=\"/packages/{href}#sha256={}\">{}</a><br>\n",
                f.hash,
                escape(&f.filename)
            )
        })
        .collect();
    page(&format!("Links for {key}"), links).into_response()
}
async fn download(
    State(index): State<Arc<Index>>,
    Path(name): Path<String>,
) -> Result<Response, StatusCode> {
    if !index.downloads.contains(&name) {
        return Err(StatusCode::NOT_FOUND);
    }
    let file = tokio::task::spawn_blocking(move || index.root.open(name))
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .map_err(|_| StatusCode::NOT_FOUND)?;
    let file = tokio::fs::File::from_std(file.into_std());
    Ok((
        [(header::CONTENT_TYPE, "application/octet-stream")],
        Body::from_stream(ReaderStream::new(file)),
    )
        .into_response())
}
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Dir::open_ambient_dir(
        std::env::var_os("PACKAGE_ROOT")
            .ok_or("Set PACKAGE_ROOT to your distribution directory")?,
        ambient_authority(),
    )?;
    let app = Router::new()
        .route("/simple", get(|| async { redirect("/simple/".into()) }))
        .route("/simple/", get(index))
        .route(
            "/simple/{name}",
            get(|Path(name): Path<String>| async move {
                if normalize(&name).is_some() {
                    redirect(format!("/simple/{name}/"))
                } else {
                    StatusCode::NOT_FOUND.into_response()
                }
            }),
        )
        .route("/simple/{name}/", get(project))
        .route("/packages/{*path}", get(download))
        .with_state(Arc::new(Index::scan(root)?));
    let listener = tokio::net::TcpListener::bind(
        std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8010".into()),
    )
    .await?;
    println!("http://{}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
