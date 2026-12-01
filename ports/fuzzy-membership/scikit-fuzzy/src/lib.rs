//! Evaluate triangular fuzzy membership.
//!
//! ```rust
//! use skfuzzy_triangle::{membership, Input};
//! let input: Input = serde_json::from_str(r##"{"vertices":[0,2,4],"samples":[0,1,2,3,4]}"##)?;
//! let result = membership(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[0.0,0.5,1.0,0.5,0.0]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs()<1e-12));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub vertices: [f64; 3],
    pub samples: Vec<f64>,
}

/// Evaluates ordered vertices a ≤ b ≤ c on supplied samples, including vertical sides and a single-point triangle.
pub fn membership(input: &Input) -> Result<Vec<f64>, &'static str> {
    let [a, b, c] = input.vertices;
    if !(a <= b && b <= c) {
        return Err("vertices must be nondecreasing");
    }
    input
        .samples
        .iter()
        .map(|&x| {
            let value = if x == b {
                1.0
            } else if a < x && x < b {
                (x - a) / (b - a)
            } else if b < x && x < c {
                (c - x) / (c - b)
            } else {
                0.0
            };
            if value.is_finite() {
                Ok(value)
            } else {
                Err("membership calculation overflow")
            }
        })
        .collect()
}
