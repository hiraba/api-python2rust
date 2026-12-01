//! Compute the first two sample L-moments.
//!
//! ```rust
//! use lmoments3_sample_lmoments::{sample_lmoments, Input};
//! let input: Input = serde_json::from_str(r##"{"samples":[3,1,7,2]}"##)?;
//! let result = sample_lmoments(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[3.25,1.5833333333333333]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs() <= 1e-12 * b.abs().max(1.0)));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub samples: Vec<f64>,
}

/// Returns L-location and L-scale from a sample of at least two finite numbers.
pub fn sample_lmoments(input: &Input) -> Result<Vec<f64>, &'static str> {
    let mut x = input.samples.clone();
    if x.len() < 2 {
        return Err("at least two observations required");
    }
    x.sort_by(f64::total_cmp);
    let n = x.len() as f64;
    let a = x.iter().sum::<f64>() / n;
    let b = x
        .iter()
        .enumerate()
        .map(|(i, v)| (2.0 * i as f64 + 1.0 - n) * v)
        .sum::<f64>()
        / (n * (n - 1.0));
    if !a.is_finite() || !b.is_finite() {
        return Err("moments exceed numeric range");
    }
    Ok(vec![a, b])
}
