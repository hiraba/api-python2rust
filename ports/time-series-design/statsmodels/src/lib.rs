//! Build regression matrices of lagged observations.
//!
//! ```rust
//! use statsmodels_lagmat::{lagmat, Input};
//! let input: Input = serde_json::from_str(r#"{"values":[10,20,30,40],"maxlag":2,"trim":"both"}"#)?;
//! let result = lagmat(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#"[[30.0,20.0,10.0],[40.0,30.0,20.0]]"#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Trim {
    Forward,
    Backward,
    Both,
    None,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub values: Vec<f64>,
    pub maxlag: usize,
    pub trim: Trim,
}

/// One numeric series with the original column included. Choose forward, backward, both or none trimming. Output is limited to one million cells.
pub fn lagmat(input: &Input) -> Result<Vec<Vec<f64>>, &'static str> {
    let n = input.values.len();
    let lag = input.maxlag;
    if lag >= n {
        return Err("maxlag must be smaller than the observation count");
    }
    let start = match input.trim {
        Trim::Both | Trim::Backward => lag,
        _ => 0,
    };
    let end = match input.trim {
        Trim::Backward | Trim::None => n + lag,
        _ => n,
    };
    if (end - start).saturating_mul(lag + 1) > 1_000_000 {
        return Err("Output exceeds one million cells");
    }
    Ok((start..end)
        .map(|row| {
            (0..=lag)
                .map(|offset| {
                    row.checked_sub(offset)
                        .and_then(|index| input.values.get(index))
                        .copied()
                        .unwrap_or(0.0)
                })
                .collect()
        })
        .collect())
}
