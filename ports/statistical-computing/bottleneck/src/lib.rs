//! Compute trailing moving averages.
//!
//! ```rust
//! use bottleneck_moving_mean::{moving_mean, Input};
//! let input: Input = serde_json::from_str(r##"{"values":[1,null,3,5],"window":2,"min_count":1}"##)?;
//! let result = moving_mean(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[1.0,1.0,3.0,4.0]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub values: Vec<Option<f64>>,
    pub window: usize,
    pub min_count: usize,
}

/// Nulls represent missing values. min_count controls how many observations are needed for each window.
pub fn moving_mean(input: &Input) -> Result<Vec<Option<f64>>, &'static str> {
    let x = &input.values;
    if input.window == 0 || input.window > x.len() || !(1..=input.window).contains(&input.min_count)
    {
        return Err("invalid window or minimum count");
    }
    let (mut sum, mut count) = (0.0, 0);
    let mut out = Vec::new();
    for (i, v) in x.iter().enumerate() {
        if i >= input.window
            && let Some(old) = x[i - input.window]
        {
            sum -= old;
            count -= 1;
        }
        if let Some(n) = v {
            sum += n;
            count += 1;
        }
        if !sum.is_finite() {
            return Err("window sum exceeds numeric range");
        }
        out.push((count >= input.min_count).then(|| sum / count as f64));
    }
    Ok(out)
}
