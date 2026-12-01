//! Filter scalar measurements with a Kalman model.
//!
//! ```rust
//! use filterpy_kalman::{filter_series, Input};
//! let input: Input = serde_json::from_str(r##"{"mean":0,"variance":1,"process":0,"noise":1,"measurements":[2]}"##)?;
//! let result = filter_series(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[[1.0,0.5]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub mean: f64,
    pub variance: f64,
    pub process: f64,
    pub noise: f64,
    pub measurements: Vec<f64>,
}

/// Returns posterior mean and variance after each measurement with identity transition and observation matrices, constant process variance and positive observation variance.
pub fn filter_series(input: &Input) -> Result<Vec<[f64; 2]>, &'static str> {
    if input.variance < 0.0 || input.process < 0.0 || input.noise <= 0.0 {
        return Err("invalid model variances");
    }
    let mut mean = input.mean;
    let mut variance = input.variance;
    let mut output = Vec::new();
    for &measurement in &input.measurements {
        let prior = variance + input.process;
        let innovation = prior + input.noise;
        if !innovation.is_finite() {
            return Err("variance overflow");
        }
        let gain = prior / innovation;
        mean += gain * (measurement - mean);
        variance = (1.0 - gain).powi(2) * prior + gain.powi(2) * input.noise;
        if !mean.is_finite() || !variance.is_finite() {
            return Err("state overflow");
        }
        output.push([mean, variance]);
    }
    Ok(output)
}
