//! Compute successive differences along one dimension.
//!
//! ```rust
//! use xarray_diff::{diff, Input};
//! let input: Input = serde_json::from_str(r#"{"values":[1,4,9,16],"order":2}"#)?;
//! let result = diff(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#"[2.0,2.0]"#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub values: Vec<f64>,
    pub order: usize,
}

/// Returns float64 values for a one-dimensional unlabelled array. The work limit is four million subtractions.
pub fn diff(input: &Input) -> Result<Vec<f64>, &'static str> {
    let mut values = input.values.clone();
    if input.order >= values.len() {
        return Ok(Vec::new());
    }
    let mut budget: usize = 4_000_000;
    for _ in 0..input.order {
        budget = budget
            .checked_sub(values.len() - 1)
            .ok_or("Too many differences")?;
        for idx in 0..values.len() - 1 {
            values[idx] = values[idx + 1] - values[idx];
            if !values[idx].is_finite() {
                return Err("Difference exceeds float64 range");
            }
        }
        values.pop();
    }
    Ok(values)
}
