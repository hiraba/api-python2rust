//! Clamp numerical settings to optional bounds.
//!
//! ```rust
//! use voluptuous_clamp::{clamp, Input};
//! let input: Input = serde_json::from_str(r##"{"values":[-2,2,9],"minimum":0,"maximum":5}"##)?;
//! let result = clamp(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[0,2,5]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs()<1e-12));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub values: Vec<f64>,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
}

/// Applies Clamp to finite scalar values using optional inclusive minimum and maximum bounds.
pub fn clamp(input: &Input) -> Result<Vec<f64>, &'static str> {
    if let (Some(a), Some(b)) = (input.minimum, input.maximum)
        && a > b
    {
        return Err("minimum exceeds maximum");
    }
    Ok(input
        .values
        .iter()
        .map(|&v| input.maximum.map_or(v, |b| v.min(b)))
        .map(|v| input.minimum.map_or(v, |a| v.max(a)))
        .collect())
}
