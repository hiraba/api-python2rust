//! Capped exponential retry delays.
//!
//! ```rust
//! use celery_backoff::{backoff, Input};
//! let input: Input = serde_json::from_str(r#"{"factor":3,"retries":4,"maximum":30}"#)?;
//! let result = backoff(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#"30"#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub factor: i64,
    pub retries: u32,
    pub maximum: i64,
}

/// Integer delays with nonnegative retry counts and jitter disabled.
pub fn backoff(input: &Input) -> Result<i64, &'static str> {
    if input.factor <= 0 || input.maximum <= 0 {
        return Ok(0);
    }
    let multiplier = 1_i64
        .checked_shl(input.retries)
        .filter(|n| *n > 0)
        .unwrap_or(i64::MAX);
    Ok(input.factor.saturating_mul(multiplier).min(input.maximum))
}
