//! Align scalar time series with dynamic time warping.
//!
//! ```rust
//! use tslearn_dtw::{dtw_distance, Input};
//! let input: Input = serde_json::from_str(r##"{"first":[1,2,3],"second":[1,2,2,4]}"##)?;
//! let result = dtw_distance(&input)?;
//! assert!((result - 1.0).abs() < 1e-10);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub first: Vec<f64>,
    pub second: Vec<f64>,
}

/// Computes the unconstrained square-root sum of squared alignment costs for nonempty univariate sequences with up to 2048 samples each.
pub fn dtw_distance(input: &Input) -> Result<f64, &'static str> {
    let a = &input.first;
    let b = &input.second;
    if a.is_empty() || b.is_empty() || a.len().max(b.len()) > 2048 {
        return Err("expected 1–2048 samples per series");
    }
    let mut row = vec![f64::INFINITY; b.len() + 1];
    row[0] = 0.0;
    for x in a {
        let mut diagonal = row[0];
        row[0] = f64::INFINITY;
        for (i, y) in b.iter().enumerate() {
            let top = row[i + 1];
            row[i + 1] = (x - y).powi(2) + diagonal.min(top).min(row[i]);
            diagonal = top;
        }
    }
    let distance = row[b.len()].sqrt();
    if distance.is_finite() {
        Ok(distance)
    } else {
        Err("alignment cost overflow")
    }
}
