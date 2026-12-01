//! Score outliers with median absolute deviation.
//!
//! ```rust
//! use pyod_mad_scores::{mad_scores, Input};
//! let input: Input = serde_json::from_str(r##"{"values":[1,2,3,7,25]}"##)?;
//! let result = mad_scores(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[0.6745,0.33725,0.0,1.349,7.4195]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs()<1e-12));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn median(x: &mut [f64]) -> f64 {
    x.sort_by(f64::total_cmp);
    let m = x.len() / 2;
    if x.len().is_multiple_of(2) {
        x[m - 1] * 0.5 + x[m] * 0.5
    } else {
        x[m]
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub values: Vec<f64>,
}

/// Returns PyOD's univariate modified Z-scores, including its zero-deviation convention.
pub fn mad_scores(input: &Input) -> Result<Vec<f64>, &'static str> {
    if input.values.is_empty() {
        return Err("empty sample");
    }
    let mut values = input.values.clone();
    let center = median(&mut values);
    let diff: Vec<_> = input.values.iter().map(|x| (x - center).abs()).collect();
    let scale = median(&mut diff.clone());
    Ok(diff
        .iter()
        .map(|&d| {
            let z = 0.6745 * d / scale;
            if z.is_nan() { 0.0 } else { z.min(f64::MAX) }
        })
        .collect())
}
