//! Calculate the original Mann–Kendall score and tau.
//!
//! ```rust
//! use pymannkendall_trend_score::{trend_score, Input};
//! let input: Input = serde_json::from_str(r##"{"series":[1,3,2,4,4]}"##)?;
//! let result = trend_score(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[7.0,0.7]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs() <= 1e-12 * b.abs().max(1.0)));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub series: Vec<f64>,
}

/// Handles ties with the original test's pair denominator. Accepts 2 to 4096 observations.
pub fn trend_score(input: &Input) -> Result<Vec<f64>, &'static str> {
    let x = &input.series;
    if !(2..=4096).contains(&x.len()) {
        return Err("expected 2 to 4096 observations");
    }
    let mut score = 0i64;
    for (i, v) in x.iter().enumerate() {
        for w in &x[i + 1..] {
            score += i64::from(w > v) - i64::from(w < v);
        }
    }
    Ok(vec![
        score as f64,
        score as f64 / ((x.len() * (x.len() - 1) / 2) as f64),
    ])
}
