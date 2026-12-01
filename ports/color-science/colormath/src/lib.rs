//! Measure CIE76 color differences.
//!
//! ```rust
//! use colormath_delta_e::{delta_e, Input};
//! let input: Input = serde_json::from_str(r##"{"reference":[50,2,-3],"samples":[[50,2,-3],[53,6,-3]]}"##)?;
//! let result = delta_e(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[0.0,5.0]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs()<1e-12));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub reference: [f64; 3],
    pub samples: Vec<[f64; 3]>,
}

/// Computes Euclidean differences from a reference CIELAB triple to a batch of samples.
pub fn delta_e(input: &Input) -> Result<Vec<f64>, &'static str> {
    let [l, a, b] = input.reference;
    input
        .samples
        .iter()
        .map(|v| {
            let d = (v[0] - l).hypot(v[1] - a).hypot(v[2] - b);
            if d.is_finite() {
                Ok(d)
            } else {
                Err("distance exceeds numeric range")
            }
        })
        .collect()
}
