//! Transform points with a two-dimensional affine matrix.
//!
//! ```rust
//! use affine_transform::{transform_points, Input};
//! let input: Input = serde_json::from_str(r##"{"matrix":[2,0,3,0,-1,4],"points":[[1,2],[-1,0]]}"##)?;
//! let result = transform_points(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[[5.0,2.0],[1.0,4.0]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub matrix: [f64; 6],
    pub points: Vec<[f64; 2]>,
}

/// Applies six row-major coefficients to a batch of (x, y) points and rejects non-finite output.
pub fn transform_points(input: &Input) -> Result<Vec<[f64; 2]>, &'static str> {
    let [a, b, c, d, e, f] = input.matrix;
    input
        .points
        .iter()
        .map(|&[x, y]| {
            let p = [a * x + b * y + c, d * x + e * y + f];
            if p.iter().all(|v| v.is_finite()) {
                Ok(p)
            } else {
                Err("coordinate overflow")
            }
        })
        .collect()
}
