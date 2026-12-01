//! Parse a delimited list of integers.
//!
//! ```rust
//! use webargs_delimited_ints::{delimited_ints, Input};
//! let input: Input = serde_json::from_str(r##"{"text":"1; -2; 003","delimiter":";"}"##)?;
//! let result = delimited_ints(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[1,-2,3]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
    pub delimiter: String,
}

/// Accepts a nonempty delimiter, signed decimal tokens and surrounding ASCII whitespace. An empty string yields an empty list.
pub fn delimited_ints(input: &Input) -> Result<Vec<i64>, &'static str> {
    if input.delimiter.is_empty() {
        return Err("empty delimiter");
    }
    if input.text.is_empty() {
        return Ok(Vec::new());
    }
    input
        .text
        .split(&input.delimiter)
        .map(|s| s.trim().parse().map_err(|_| "invalid signed integer"))
        .collect()
}
