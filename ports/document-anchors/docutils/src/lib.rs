//! Generate Docutils document identifiers.
//!
//! ```rust
//! use docutils_id::{make_id, Input};
//! let input: Input = serde_json::from_str(r#"{"text":"2.1  HTTP & JSON APIs"}"#)?;
//! let result = make_id(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#""http-json-apis""#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
}

/// Accepts ASCII headings. Separators collapse to one hyphen and leading digits are removed.
pub fn make_id(input: &Input) -> Result<String, &'static str> {
    if !input.text.is_ascii() {
        return Err("Expected an ASCII heading");
    }
    let mut id = String::new();
    let mut separator = false;
    for c in input.text.chars() {
        if c.is_ascii_alphanumeric() {
            if id.is_empty() && c.is_ascii_digit() {
                continue;
            }
            if separator && !id.is_empty() {
                id.push('-');
            }
            id.push(c.to_ascii_lowercase());
            separator = false;
        } else {
            separator = true;
        }
    }
    Ok(id)
}
