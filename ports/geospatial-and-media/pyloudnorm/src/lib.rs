//! Normalize audio sample peaks.
//!
//! ```rust
//! use pyloudnorm_peak_normalize::{peak_normalize, Input};
//! let input: Input = serde_json::from_str(r##"{"samples":[0.25,-0.5,0],"target_db":-6}"##)?;
//! let result = peak_normalize(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[0.2505936168136361,-0.5011872336272722,0.0]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs() <= 1e-12 * b.abs().max(1.0)));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub samples: Vec<f64>,
    pub target_db: f64,
}

/// Applies a target peak in dBFS to a nonempty mono vector with a nonzero peak.
pub fn peak_normalize(input: &Input) -> Result<Vec<f64>, &'static str> {
    let peak = input.samples.iter().fold(0.0_f64, |a, v| a.max(v.abs()));
    if peak == 0.0 {
        return Err("expected a nonzero peak");
    }
    let target = 10f64.powf(input.target_db / 20.);
    if !target.is_finite() {
        return Err("target exceeds numeric range");
    }
    Ok(input.samples.iter().map(|v| (v / peak) * target).collect())
}
