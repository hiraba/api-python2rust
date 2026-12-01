//! Generate capped exponential retry intervals.
//!
//! ```rust
//! use backoff_exponential::{exponential, Input};
//! let input: Input = serde_json::from_str(r##"{"base":2,"factor":3,"cap":20,"count":6}"##)?;
//! let result = exponential(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[3,6,12,20,20,20]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub base: u64,
    pub factor: u64,
    pub cap: Option<u64>,
    pub count: usize,
}

/// Generates the requested number of terms with positive integer base and factor, optional cap and no jitter.
pub fn exponential(input: &Input) -> Result<Vec<u64>, &'static str> {
    if input.base == 0 || input.factor == 0 || input.count > 4096 {
        return Err("invalid base, factor or count");
    }
    let limit = input.cap.unwrap_or(u64::MAX);
    let mut value = input.factor.min(limit);
    let mut result = Vec::new();
    for i in 0..input.count {
        result.push(value);
        if i + 1 < input.count {
            value = match value.checked_mul(input.base) {
                Some(next) => next.min(limit),
                None if input.cap.is_some() => limit,
                None => return Err("interval overflow"),
            };
        }
    }
    Ok(result)
}
