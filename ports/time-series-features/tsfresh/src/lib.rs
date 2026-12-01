//! Compute time-series change and crossing features.
//!
//! ```rust
//! use tsfresh_series_features::{series_features, Input};
//! let input: Input = serde_json::from_str(r##"{"values":[1,2,2,-1,4],"threshold":1}"##)?;
//! let result = series_features(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[9.0,3,2]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs()<1e-12));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub values: Vec<f64>,
    pub threshold: f64,
}

/// Returns absolute sum of changes, threshold crossing count and longest run above the mean for a nonempty series.
pub fn series_features(input: &Input) -> Result<Vec<f64>, &'static str> {
    let x = &input.values;
    if x.is_empty() {
        return Err("empty series");
    }
    let mean = x.iter().sum::<f64>() / x.len() as f64;
    let changes = x.windows(2).map(|w| (w[1] - w[0]).abs()).sum::<f64>();
    if !changes.is_finite() || !mean.is_finite() {
        return Err("series exceeds numeric range");
    }
    let crossings = x
        .windows(2)
        .filter(|w| (w[0] > input.threshold) != (w[1] > input.threshold))
        .count();
    let (mut longest, mut run) = (0, 0);
    for v in x {
        if *v > mean {
            run += 1;
            longest = longest.max(run);
        } else {
            run = 0;
        }
    }
    Ok(vec![changes, crossings as f64, longest as f64])
}
