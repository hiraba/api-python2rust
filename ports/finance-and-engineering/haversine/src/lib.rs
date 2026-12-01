//! Measure great-circle distance.
//!
//! ```rust
//! use haversine_great_circle::{great_circle, Input};
//! let input: Input = serde_json::from_str(r##"{"start":[0,0],"end":[0,90],"unit":"km"}"##)?;
//! let result = great_circle(&input)?;
//! assert!((result - 10007.55722101796).abs() < 1e-10);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub start: [f64; 2],
    pub end: [f64; 2],
    pub unit: String,
}

/// Accepts latitude/longitude pairs in degrees and km, m, mi or nmi for the result.
pub fn great_circle(input: &Input) -> Result<f64, &'static str> {
    for [lat, lon] in [input.start, input.end] {
        if lat.abs() > 90. || lon.abs() > 180. {
            return Err("invalid coordinates");
        }
    }
    let factor = match input.unit.as_str() {
        "km" => 1.,
        "m" => 1000.,
        "mi" => 0.621371192,
        "nmi" => 0.539956803,
        _ => return Err("unknown unit"),
    };
    let [a, x] = input.start.map(f64::to_radians);
    let [b, y] = input.end.map(f64::to_radians);
    let h = ((b - a) * 0.5).sin().powi(2) + a.cos() * b.cos() * ((y - x) * 0.5).sin().powi(2);
    Ok(2. * h.clamp(0., 1.).sqrt().asin() * 6371.0088 * factor)
}
