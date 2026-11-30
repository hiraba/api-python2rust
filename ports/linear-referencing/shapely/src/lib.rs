//! Locate a point along a 2D polyline.
//!
//! ```rust
//! use shapely_interpolate::{interpolate, Input};
//! let input: Input = serde_json::from_str(r#"{"vertices":[[0,0],[3,0],[3,4]],"distance":-2,"normalized":false}"#)?;
//! let result = interpolate(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[3.0,2.0]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub vertices: Vec<[f64; 2]>,
    pub distance: f64,
    pub normalized: bool,
}

/// Use a finite planar LineString of at least two vertices. Negative distances are measured from the end. Normalized distances are fractions of the total length.
pub fn interpolate(input: &Input) -> Result<[f64; 2], &'static str> {
    if input.vertices.len() < 2 {
        return Err("Expected at least two vertices");
    }
    let length = |w: &[[f64; 2]]| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
    let total = input.vertices.windows(2).map(length).sum::<f64>();
    if !total.is_finite() {
        return Err("Line length exceeds float64");
    }
    let mut distance = if input.normalized {
        input.distance * total
    } else {
        input.distance
    };
    if distance < 0.0 {
        distance += total;
    }
    if distance <= 0.0 {
        return Ok(input.vertices[0]);
    }
    for w in input.vertices.windows(2) {
        let segment = length(w);
        if segment > 0.0 && distance <= segment {
            let t = distance / segment;
            return Ok(std::array::from_fn(|i| w[0][i] + (w[1][i] - w[0][i]) * t));
        }
        distance -= segment;
    }
    Ok(*input.vertices.last().unwrap())
}
