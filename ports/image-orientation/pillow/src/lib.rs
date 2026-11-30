//! Decoded-pixel equivalents of Pillow ImageOps.mirror and ImageOps.flip on RGBA PNGs.
//!
//! ```rust
//! use pillow_orientation::{transform_png, Operation};
//! let pixels = include_bytes!("../sample.png");
//! let mirrored = transform_png(pixels, Operation::Mirror)?;
//! assert!(mirrored.starts_with(b"\x89PNG"));
//! # Ok::<(), &'static str>(())
//! ```
use image::{DynamicImage, ImageFormat, ImageReader};
use std::io::Cursor;
#[derive(Clone, Copy)]
pub enum Operation {
    Mirror,
    Flip,
}

pub fn transform_png(bytes: &[u8], operation: Operation) -> Result<Vec<u8>, &'static str> {
    if bytes.len() > 4 * 1024 * 1024 {
        return Err("PNG exceeds 4 MiB");
    }
    let mut reader = ImageReader::with_format(Cursor::new(bytes), ImageFormat::Png);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(2048);
    limits.max_image_height = Some(2048);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    let mut image = reader
        .decode()
        .map_err(|_| "Expected a PNG up to 2048 by 2048 pixels")?
        .to_rgba8();
    match operation {
        Operation::Mirror => image::imageops::flip_horizontal_in_place(&mut image),
        Operation::Flip => image::imageops::flip_vertical_in_place(&mut image),
    }
    let mut buffer = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(image)
        .write_to(&mut buffer, ImageFormat::Png)
        .map_err(|_| "Could not encode PNG")?;
    Ok(buffer.into_inner())
}
