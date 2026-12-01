//! Estimate normalized sample autocorrelation.
//!
//! ```rust
//! use emcee_autocorrelation::{autocorrelation, Input};
//! let input: Input = serde_json::from_str(r##"{"samples":[1,2,3,4]}"##)?;
//! let result = autocorrelation(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[1.0,0.24999999999999994,-0.3,-0.45]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs()<1e-12));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub samples: Vec<f64>,
}

/// Returns one coefficient per lag from a nonconstant series of 2–2048 finite samples. Uses the centered, zero-padded correlation convention of emcee.
pub fn autocorrelation(input: &Input) -> Result<Vec<f64>, &'static str> {
    let n = input.samples.len();
    if !(2..=2048).contains(&n) {
        return Err("expected 2–2048 samples");
    }
    let mean = input.samples.iter().sum::<f64>() / n as f64;
    let centered: Vec<_> = input.samples.iter().map(|v| v - mean).collect();
    let norm = centered.iter().map(|v| v * v).sum::<f64>();
    if !norm.is_finite() || norm <= 0.0 || input.samples.iter().all(|v| *v == input.samples[0]) {
        return Err("series must have finite positive variance");
    }
    Ok((0..n)
        .map(|lag| {
            centered
                .iter()
                .zip(&centered[lag..])
                .map(|(a, b)| a * b)
                .sum::<f64>()
                / norm
        })
        .collect())
}
