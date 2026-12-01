//! Format integer English ordinals.
//!
//! ```rust
//! use inflect_ordinal::{ordinal, Input};
//! let input: Input = serde_json::from_str(r##"{"number":122}"##)?;
//! let result = ordinal(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""122nd""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub number: i64,
}

/// Supports signed 64-bit integers including negative ordinals and the 11th–13th exceptions.
pub fn ordinal(input: &Input) -> Result<String, &'static str> {
    let n = input.number.unsigned_abs();
    let suffix = if (11..=13).contains(&(n % 100)) {
        "th"
    } else {
        match n % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        }
    };
    Ok(format!("{}{suffix}", input.number))
}
