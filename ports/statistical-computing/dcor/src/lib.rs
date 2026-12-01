//! Calculate squared distance covariance.
//!
//! ```rust
//! use dcor_distance_covariance::{distance_covariance, Input};
//! let input: Input = serde_json::from_str(r##"{"x":[1,2,4,3],"y":[0,3,1,2]}"##)?;
//! let result = distance_covariance(&input)?;
//! assert!((result - 0.4375).abs() < 1e-10);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub x: Vec<f64>,
    pub y: Vec<f64>,
}

/// Computes the biased empirical squared distance covariance of two equal-length univariate samples, up to 2048 pairs.
pub fn distance_covariance(input: &Input) -> Result<f64, &'static str> {
    let n = input.x.len();
    if n != input.y.len() || !(1..=2048).contains(&n) {
        return Err("expected 1 to 2048 paired observations");
    }
    let means = |v: &[f64]| {
        v.iter()
            .map(|a| v.iter().map(|b| (a - b).abs()).sum::<f64>() / n as f64)
            .collect::<Vec<_>>()
    };
    let (mx, my) = (means(&input.x), means(&input.y));
    let (gx, gy) = (
        mx.iter().sum::<f64>() / n as f64,
        my.iter().sum::<f64>() / n as f64,
    );
    let mut sum = 0.;
    for i in 0..n {
        for j in 0..n {
            let ax = (input.x[i] - input.x[j]).abs() - mx[i] - mx[j] + gx;
            let ay = (input.y[i] - input.y[j]).abs() - my[i] - my[j] + gy;
            sum += ax * ay;
        }
    }
    let value = sum / (n * n) as f64;
    if !value.is_finite() {
        return Err("result exceeds numeric range");
    }
    Ok(value)
}
