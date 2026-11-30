//! Format elapsed or remaining seconds for progress displays.
//!
//! ```rust
//! use tqdm_interval::{format_interval, Input};
//! let input: Input = serde_json::from_str(r#"{"seconds":3661.9}"#)?;
//! let result = format_interval(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""1:01:01""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub seconds: f64,
}

/// Finite seconds with magnitude below 2^53 are truncated toward zero. Preserves the sign of a negative fractional duration.
pub fn format_interval(input: &Input) -> Result<String, &'static str> {
    if !input.seconds.is_finite() || input.seconds.abs() >= 9007199254740992.0 {
        return Err("Duration outside supported range");
    }
    let total = input.seconds.abs() as u64;
    let hours = total / 3600;
    let minutes = total / 60 % 60;
    let seconds = total % 60;
    let sign = if input.seconds < 0.0 { "-" } else { "" };
    Ok(if hours > 0 {
        format!("{sign}{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{sign}{minutes:02}:{seconds:02}")
    })
}
