//! Compute spherical great-circle distances.
//!
//! ```rust
//! use geopy_great_circle::{kilometers, Input};
//! let input: Input = serde_json::from_str(r#"{"from":[35.68,139.76],"to":[34.69,135.5]}"#)?;
//! let result = kilometers(&input)?;
//! assert!((result - 402.4523172255343).abs() < 1e-9);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub from: [f64; 2],
    pub to: [f64; 2],
}

/// Inputs are latitude/longitude pairs in degrees. Uses geopy's mean Earth radius of 6371.009 km. Longitude is limited to ±180 degrees.
pub fn kilometers(input: &Input) -> Result<f64, &'static str> {
    for [lat, lon] in [input.from, input.to] {
        if lat.abs() > 90.0 || lon.abs() > 180.0 {
            return Err("Coordinate outside geographic range");
        }
    }
    let [a, x] = input.from.map(f64::to_radians);
    let [b, y] = input.to.map(f64::to_radians);
    let (sd, cd) = (y - x).sin_cos();
    let (sa, ca) = a.sin_cos();
    let (sb, cb) = b.sin_cos();
    let cross = (cb * sd).hypot(ca * sb - sa * cb * cd);
    Ok(6371.009 * cross.atan2(sa * sb + ca * cb * cd))
}
