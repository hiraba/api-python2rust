//! Select evenly spaced colors from a palette.
//!
//! ```rust
//! use bokeh_linear_palette::{linear_palette, Input};
//! let input: Input = serde_json::from_str(r#"{"palette":["navy","blue","cyan","white"],"count":3}"#)?;
//! let result = linear_palette(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["navy","blue","white"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub palette: Vec<String>,
    pub count: usize,
}

/// Uses the reference linspace/floor rule. The requested count ranges from zero through the input length.
pub fn linear_palette(input: &Input) -> Result<Vec<String>, &'static str> {
    let n = input.count;
    if n > input.palette.len() {
        return Err("Count exceeds palette length");
    }
    if n < 2 {
        return Ok(input.palette.iter().take(n).cloned().collect());
    }
    let last = input.palette.len() - 1;
    let step = last as f64 / (n - 1) as f64;
    Ok((0..n)
        .map(|i| {
            let k = if i == n - 1 {
                last
            } else {
                (i as f64 * step).floor() as usize
            };
            input.palette[k].clone()
        })
        .collect())
}
