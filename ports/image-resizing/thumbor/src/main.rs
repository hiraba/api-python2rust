use axum::{
    Router,
    extract::{Path, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use image::{DynamicImage, ImageFormat, ImageReader, Rgb, RgbImage, imageops::FilterType};
use std::{
    fs::File,
    io::{BufReader, Cursor},
    path::{Component, Path as FsPath, PathBuf},
    sync::Arc,
};
use tokio::sync::Semaphore;

#[derive(Clone)]
struct Config {
    root: Option<PathBuf>,
    slots: Arc<Semaphore>,
}

fn load(root: Option<&FsPath>, name: &str) -> Result<DynamicImage, StatusCode> {
    let path = FsPath::new(name);
    if !path.components().all(|c| matches!(c, Component::Normal(_)))
        || name.contains('\\')
        || !path
            .extension()
            .is_some_and(|v| v.eq_ignore_ascii_case("png"))
    {
        return Err(StatusCode::NOT_FOUND);
    }
    let Some(root) = root else {
        if name != "demo.png" {
            return Err(StatusCode::NOT_FOUND);
        }
        return Ok(RgbImage::from_fn(320, 160, |x, y| {
            Rgb([
                if x < 160 { 32 } else { 224 },
                if y < 80 { 48 } else { 196 },
                120,
            ])
        })
        .into());
    };
    let resolved = root
        .join(path)
        .canonicalize()
        .map_err(|_| StatusCode::NOT_FOUND)?;
    if !resolved.starts_with(root) || !resolved.is_file() {
        return Err(StatusCode::NOT_FOUND);
    }
    let file = File::open(resolved).map_err(|_| StatusCode::NOT_FOUND)?;
    let mut reader = ImageReader::with_format(BufReader::new(file), ImageFormat::Png);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(128 * 1024 * 1024);
    reader.limits(limits);
    reader
        .decode()
        .map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)
}

fn resize(image: DynamicImage, w: u32, h: u32) -> Result<Vec<u8>, StatusCode> {
    let (sw, sh) = (image.width(), image.height());
    let scaled = if sw <= w && sh <= h {
        image
    } else {
        let (width, height) = if u64::from(sw) * u64::from(h) >= u64::from(sh) * u64::from(w) {
            (
                w,
                ((u64::from(sh) * u64::from(w) + u64::from(sw) / 2) / u64::from(sw)).max(1) as u32,
            )
        } else {
            (
                ((u64::from(sw) * u64::from(h) + u64::from(sh) / 2) / u64::from(sh)).max(1) as u32,
                h,
            )
        };
        image.resize_exact(width, height, FilterType::Lanczos3)
    };
    let mut buffer = Cursor::new(Vec::new());
    scaled
        .write_to(&mut buffer, ImageFormat::Png)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(buffer.into_inner())
}
async fn fit(
    State(cfg): State<Config>,
    Path((bounds, name)): Path<(String, String)>,
) -> Result<Response, StatusCode> {
    let (w, h) = bounds.split_once('x').ok_or(StatusCode::BAD_REQUEST)?;
    let dim = |s: &str| {
        s.parse::<u32>()
            .ok()
            .filter(|n| (1..=4096).contains(n))
            .ok_or(StatusCode::BAD_REQUEST)
    };
    let (w, h) = (dim(w)?, dim(h)?);
    let permit = cfg
        .slots
        .acquire_owned()
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    let bytes = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        resize(load(cfg.root.as_deref(), &name)?, w, h)
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)??;
    Ok(([(header::CONTENT_TYPE, "image/png")], bytes).into_response())
}
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::env::var_os("IMAGE_ROOT")
        .map(|p| PathBuf::from(p).canonicalize())
        .transpose()?;
    if root.as_ref().is_some_and(|p| !p.is_dir()) {
        return Err("IMAGE_ROOT must be a directory".into());
    }
    let app = Router::new()
        .route("/unsafe/fit-in/{bounds}/{*name}", get(fit))
        .with_state(Config {
            root,
            slots: Arc::new(Semaphore::new(2)),
        });
    let listener = tokio::net::TcpListener::bind(
        std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8006".into()),
    )
    .await?;
    println!("http://{}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
