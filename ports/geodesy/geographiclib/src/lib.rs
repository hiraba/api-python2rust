//! Compute spherical geodesic distance.
//!
//! ```rust
//! use geographiclib_spherical_distance::{spherical_distance, Input};
//! let input: Input = serde_json::from_str(r##"{"first":[0,0],"second":[0,90],"radius":1}"##)?;
//! let result = spherical_distance(&input)?;
//! assert!((result - 1.5707963267948966).abs() < 1e-10);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub first: [f64; 2],
    pub second: [f64; 2],
    pub radius: f64,
}

/// Solves the inverse problem on a sphere with a positive radius and coordinates in degrees. Returns distance in the radius unit.
pub fn spherical_distance(input: &Input) -> Result<f64, &'static str> {
    let [lat1, lon1] = input.first;
    let [lat2, lon2] = input.second;
    if lat1.abs() > 90.0 || lat2.abs() > 90.0 || input.radius <= 0.0 {
        return Err("invalid latitude or radius");
    }
    let (s1, c1) = lat1.to_radians().sin_cos();
    let (s2, c2) = lat2.to_radians().sin_cos();
    let (s, c) = ((lon2 % 360.0) - (lon1 % 360.0)).to_radians().sin_cos();
    let angle = (c2 * s)
        .hypot(c1 * s2 - s1 * c2 * c)
        .atan2(s1 * s2 + c1 * c2 * c);
    let d = angle * input.radius;
    if !d.is_finite() {
        return Err("distance exceeds numeric range");
    }
    Ok(d)
}
