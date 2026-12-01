//! Project WGS84 coordinates to Web Mercator.
//!
//! ```rust
//! use pyproj_web_mercator::{web_mercator, Input};
//! let input: Input = serde_json::from_str(r##"{"longitude":139.75,"latitude":35.68}"##)?;
//! let result = web_mercator(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[15556898.838359982,4256678.731903624]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs() <= 1e-12 * b.abs().max(1.0)));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub longitude: f64,
    pub latitude: f64,
}

/// Returns EPSG:3857 metres for longitude in [-180,180] and latitude within the normal web-tile extent.
pub fn web_mercator(input: &Input) -> Result<Vec<f64>, &'static str> {
    if input.longitude.abs() > 180.0 || input.latitude.abs() > 85.0511287798066 {
        return Err("outside web map extent");
    }
    let r = 6378137.;
    Ok(vec![
        r * input.longitude.to_radians(),
        r * input.latitude.to_radians().tan().asinh(),
    ])
}
