//! Compute independent-sample Cohen's d.
//!
//! ```rust
//! use pingouin_cohen_d::{cohen_d, Input};
//! let input: Input = serde_json::from_str(r##"{"x":[2,3,4],"y":[3,6,8,9]}"##)?;
//! let result = cohen_d(&input)?;
//! assert!((result - -1.631883414420549).abs() < 1e-10);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub x: Vec<f64>,
    pub y: Vec<f64>,
}

/// Uses pooled sample variance with at least two observations per group and positive pooled deviation.
pub fn cohen_d(input: &Input) -> Result<f64, &'static str> {
    let stats = |x: &[f64]| {
        if x.len() < 2 {
            return Err("at least two values per group");
        }
        let m = x.iter().sum::<f64>() / x.len() as f64;
        Ok((m, x.iter().map(|v| (v - m).powi(2)).sum::<f64>()))
    };
    let (mx, sx) = stats(&input.x)?;
    let (my, sy) = stats(&input.y)?;
    let d = (mx - my) / ((sx + sy) / (input.x.len() + input.y.len() - 2) as f64).sqrt();
    if !d.is_finite() {
        return Err("undefined effect size");
    }
    Ok(d)
}
