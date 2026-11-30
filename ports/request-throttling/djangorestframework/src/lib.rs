//! Parse request quotas and throttle periods.
//!
//! ```rust
//! use drf_throttle_rate::{parse_rate, Input};
//! let input: Input = serde_json::from_str(r#"{"rate":"120/hour"}"#)?;
//! let result = parse_rate(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[120,3600]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub rate: Option<String>,
}

/// Parses a signed decimal i64 quota and the first character of the unit (s, m, h or d). A null rate yields two nulls.
pub fn parse_rate(input: &Input) -> Result<(Option<i64>, Option<u32>), &'static str> {
    let Some(rate) = &input.rate else {
        return Ok((None, None));
    };
    let (count, unit) = rate.split_once('/').ok_or("Expected count/unit")?;
    if unit.contains('/') {
        return Err("Expected one slash");
    }
    let count = count
        .trim()
        .parse::<i64>()
        .map_err(|_| "Expected decimal integer quota")?;
    let seconds = match unit.chars().next() {
        Some('s') => 1,
        Some('m') => 60,
        Some('h') => 3600,
        Some('d') => 86400,
        _ => return Err("Unknown throttle unit"),
    };
    Ok((Some(count), Some(seconds)))
}
