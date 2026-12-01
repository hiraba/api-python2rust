//! Convert configuration values to booleans.
//!
//! ```rust
//! use attrs_boolean::{to_bool, Input};
//! let input: Input = serde_json::from_str(r##"{"value":"ON"}"##)?;
//! let result = to_bool(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"true"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub value: serde_json::Value,
}

/// Accepts case-insensitive boolean tokens, JSON booleans and integers 0 or 1.
pub fn to_bool(input: &Input) -> Result<bool, &'static str> {
    let token = match &input.value {
        serde_json::Value::Bool(b) => return Ok(*b),
        serde_json::Value::String(s) => s.to_ascii_lowercase(),
        serde_json::Value::Number(n) => n.to_string(),
        _ => return Err("expected a boolean, string or integer"),
    };
    match token.as_str() {
        "true" | "t" | "yes" | "y" | "on" | "1" => Ok(true),
        "false" | "f" | "no" | "n" | "off" | "0" => Ok(false),
        _ => Err("unknown boolean token"),
    }
}
