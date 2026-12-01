//! Convert Cartesian coordinates to spherical coordinates.
//!
//! ```rust
//! use astropy_spherical::{spherical, Input};
//! let input: Input = serde_json::from_str(r##"{"x":1,"y":0,"z":0}"##)?;
//! let result = spherical(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[1.0,0.0,0.0]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// Returns radius, latitude and longitude in that order. Angles are in radians and longitude uses the interval [0, 2π).
pub fn spherical(input: &Input) -> Result<[f64; 3], &'static str> {
    let xy_squared = input.x * input.x + input.y * input.y;
    let radius = (xy_squared + input.z * input.z).sqrt();
    if !radius.is_finite() {
        return Err("squared radius exceeds the floating-point range");
    }
    let latitude = if input.z == 0.0 {
        0.0
    } else {
        input.z.atan2(xy_squared.sqrt())
    };
    let mut longitude = if xy_squared == 0.0 {
        0.0
    } else {
        input.y.atan2(input.x)
    };
    if longitude < 0.0 {
        longitude += std::f64::consts::TAU;
        // Rounding a tiny negative angle upwards can produce exactly one turn.
        if longitude >= std::f64::consts::TAU {
            longitude = 0.0;
        }
    }
    Ok([radius, latitude, longitude])
}
