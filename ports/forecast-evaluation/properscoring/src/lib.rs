//! Score an ensemble forecast with CRPS.
//!
//! ```rust
//! use properscoring_ensemble_crps::{ensemble_crps, Input};
//! let input: Input = serde_json::from_str(r##"{"observation":2,"forecasts":[4,1,3]}"##)?;
//! let result = ensemble_crps(&input)?;
//! assert!((result - 0.6666666666666667).abs() < 1e-10);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub observation: f64,
    pub forecasts: Vec<f64>,
}

/// Computes the unweighted continuous ranked probability score for a scalar observation and nonempty ensemble.
pub fn ensemble_crps(input: &Input) -> Result<f64, &'static str> {
    let mut x = input.forecasts.clone();
    if x.is_empty() {
        return Err("empty ensemble");
    }
    x.sort_by(f64::total_cmp);
    let n = x.len() as f64;
    let error = x.iter().map(|v| (v - input.observation).abs()).sum::<f64>() / n;
    // Each adjacent gap separates i lower forecasts from n - i upper forecasts.
    let spread = x
        .windows(2)
        .enumerate()
        .map(|(k, pair)| {
            let fraction = (k + 1) as f64 / n;
            (pair[1] - pair[0]) * fraction * (1.0 - fraction)
        })
        .sum::<f64>();
    let score = error - spread;
    if !score.is_finite() {
        return Err("score exceeds numeric range");
    }
    Ok(score)
}
