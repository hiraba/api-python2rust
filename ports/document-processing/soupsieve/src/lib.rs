//! Escape CSS identifiers.
//!
//! ```rust
//! use soupsieve_escape_identifier::{escape_identifier, Input};
//! let input: Input = serde_json::from_str(r##"{"value":"2 red#雪"}"##)?;
//! let result = escape_identifier(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""\\32 \\ red\\#雪""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub value: String,
}

/// Implements CSSOM identifier escaping for control characters, initial digits, punctuation and Unicode.
pub fn escape_identifier(input: &Input) -> Result<String, &'static str> {
    use std::fmt::Write;
    let s = &input.value;
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        let n = c as u32;
        if n == 0 {
            out.push('\u{fffd}');
        } else if (1..=31).contains(&n)
            || n == 127
            || c.is_ascii_digit() && (i == 0 || i == 1 && s.starts_with('-'))
        {
            write!(out, "\\{n:x} ").unwrap();
        } else if (c.is_ascii_alphanumeric() || matches!(c, '-' | '_') || !c.is_ascii()) && s != "-"
        {
            out.push(c);
        } else {
            out.push('\\');
            out.push(c);
        }
    }
    Ok(out)
}
