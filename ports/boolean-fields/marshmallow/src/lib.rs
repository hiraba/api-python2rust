//! Deserialize boolean fields using Marshmallow tokens.
//!
//! ```rust
//! use marshmallow_boolean::{deserialize_bool, Input};
//! let input: Input = serde_json::from_str(r#"{"value":"YES"}"#)?;
//! let result = deserialize_bool(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#"true"#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub value: serde_json::Value,
}

/// Uses the default truthy and falsy sets. Accepts booleans, numeric 0 or 1 and the exact string spellings recognized by the field.
pub fn deserialize_bool(input: &Input) -> Result<bool, &'static str> {
    use serde_json::Value;
    match &input.value {
        Value::Bool(b) => Ok(*b),
        Value::Number(n) if n.as_f64() == Some(1.0) => Ok(true),
        Value::Number(n) if n.as_f64() == Some(0.0) => Ok(false),
        Value::String(s) => match s.as_str() {
            "Y" | "T" | "ON" | "TRUE" | "True" | "YES" | "On" | "1" | "true" | "Yes" | "y"
            | "on" | "yes" | "t" => Ok(true),
            "N" | "FALSE" | "off" | "f" | "Off" | "n" | "NO" | "0" | "No" | "no" | "False"
            | "F" | "false" | "OFF" => Ok(false),
            _ => Err("Invalid boolean"),
        },
        _ => Err("Invalid boolean"),
    }
}
