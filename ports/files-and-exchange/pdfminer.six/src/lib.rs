//! Transform a PDF point.
//!
//! ```rust
//! use pdfminer_six_page_transform::{page_transform, Input};
//! let input: Input = serde_json::from_str(r##"{"matrix":[0,1,-1,0,10,20],"point":[3,4]}"##)?;
//! let result = page_transform(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[6,23]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs() <= 1e-12 * b.abs().max(1.0)));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub matrix: [f64; 6],
    pub point: [f64; 2],
}

/// Applies the six PDF affine matrix coefficients to a point and returns its two page coordinates.
pub fn page_transform(input: &Input) -> Result<Vec<f64>, &'static str> {
    let [a, b, c, d, e, f] = input.matrix;
    let [x, y] = input.point;
    let result = vec![a * x + c * y + e, b * x + d * y + f];
    if result.iter().any(|v| !v.is_finite()) {
        return Err("coordinate overflow");
    }
    Ok(result)
}
