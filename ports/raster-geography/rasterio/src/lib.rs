//! Map geographic bounds to a raster window.
//!
//! ```rust
//! use rasterio_bounds_window::{bounds_window, Input};
//! let input: Input = serde_json::from_str(r##"{"origin":[100,200],"pixel":[10,5],"bounds":[110,180,150,195]}"##)?;
//! let result = bounds_window(&input)?;
//! assert!(result.iter().zip([1.0, 1.0, 4.0, 3.0]).all(|(a,b)| (*a-b).abs() < 1e-9));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub origin: [f64; 2],
    pub pixel: [f64; 2],
    pub bounds: [f64; 4],
}

/// Uses a north-up affine transform with positive pixel widths and heights. Returns column offset, row offset, width and height in pixels.
pub fn bounds_window(input: &Input) -> Result<[f64; 4], &'static str> {
    let [left, bottom, right, top] = input.bounds;
    let [x, y] = input.origin;
    let [w, h] = input.pixel;
    if w <= 0.0 || h <= 0.0 || right < left || top < bottom {
        return Err("invalid pixel size or bounds");
    }
    let result = [
        (left - x) / w,
        (y - top) / h,
        (right - left) / w,
        (top - bottom) / h,
    ];
    if result.iter().any(|v| !v.is_finite()) {
        return Err("window exceeds numeric range");
    }
    Ok(result)
}
