//! Find a sample's highest density interval.
//!
//! ```rust
//! use arviz_credible_interval::{credible_interval, Input};
//! let input: Input = serde_json::from_str(r##"{"samples":[1,2,8,3,20],"probability":0.5}"##)?;
//! let result = credible_interval(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[1.0,3.0]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs() <= 1e-12 * b.abs().max(1.0)));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub samples: Vec<f64>,
    pub probability: f64,
}

/// Uses the shortest contiguous interval in sorted one-dimensional samples, choosing the first minimum-width interval.
pub fn credible_interval(input: &Input) -> Result<Vec<f64>, &'static str> {
    if input.samples.is_empty() || !(input.probability > 0.0 && input.probability < 1.0) {
        return Err("expected samples and probability in (0,1)");
    }
    let mut x = input.samples.clone();
    x.sort_by(f64::total_cmp);
    let span = (input.probability * x.len() as f64).floor() as usize;
    let i = (0..x.len() - span)
        .min_by(|&a, &b| (x[a + span] - x[a]).total_cmp(&(x[b + span] - x[b])))
        .unwrap();
    Ok(vec![x[i], x[i + span]])
}
