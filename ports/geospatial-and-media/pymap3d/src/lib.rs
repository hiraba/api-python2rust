//! Convert geodetic coordinates to Earth-centered coordinates.
//!
//! ```rust
//! use pymap3d_ecef_position::{ecef_position, Input};
//! let input: Input = serde_json::from_str(r##"{"latitude":0,"longitude":0,"height":120}"##)?;
//! let result = ecef_position(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[6378257.0,0.0,0.0]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs() <= 1e-12 * b.abs().max(1.0)));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub latitude: f64,
    pub longitude: f64,
    pub height: f64,
}

/// Uses the WGS84 ellipsoid, degrees and ellipsoidal height in metres. Returns X, Y and Z in metres.
pub fn ecef_position(input: &Input) -> Result<Vec<f64>, &'static str> {
    if input.latitude.abs() > 90.0 || input.longitude.abs() > 180.0 {
        return Err("invalid coordinates");
    }
    let a = 6378137.0;
    let f = 1.0 / 298.257223563;
    let e = f * (2.0 - f);
    let (s, c) = input.latitude.to_radians().sin_cos();
    let (sl, cl) = input.longitude.to_radians().sin_cos();
    let n = a / (1.0 - e * s * s).sqrt();
    Ok(vec![
        (n + input.height) * c * cl,
        (n + input.height) * c * sl,
        (n * (1. - e) + input.height) * s,
    ])
}
