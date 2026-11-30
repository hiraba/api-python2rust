//! Format English ordinal numbers.
//!
//! ```rust
//! use humanize_ordinal::{ordinal, Input};
//! let input: Input = serde_json::from_str(r#"{"value":102}"#)?;
//! let result = ordinal(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#""102nd""#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub value: i64,
}

/// Uses the default English locale and signed 64-bit integers. Negative inputs follow Python modulo rules.
pub fn ordinal(input: &Input) -> Result<String, &'static str> {
    let value = input.value;
    let suffix = match (value.rem_euclid(100), value.rem_euclid(10)) {
        (11..=13, _) => "th",
        (_, 1) => "st",
        (_, 2) => "nd",
        (_, 3) => "rd",
        _ => "th",
    };
    Ok(format!("{value}{suffix}"))
}
