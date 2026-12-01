//! Quote a TOML basic string.
//!
//! ```rust
//! use tomlkit_basic_string::{quote_string, Input};
//! let input: Input = serde_json::from_str(r##"{"value":"first\nsecond"}"##)?;
//! let result = quote_string(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""\"first\\nsecond\"""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub value: String,
}

/// Produces a double-quoted single-line TOML literal, escaping control characters and retaining printable Unicode.
pub fn quote_string(input: &Input) -> Result<String, &'static str> {
    use std::fmt::Write;
    let mut output = String::from("\"");
    for c in input.value.chars() {
        match c {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\u{8}' => output.push_str("\\b"),
            '\t' => output.push_str("\\t"),
            '\n' => output.push_str("\\n"),
            '\u{c}' => output.push_str("\\f"),
            '\r' => output.push_str("\\r"),
            '\0'..='\u{1f}' | '\u{7f}' => write!(output, "\\u{:04x}", u32::from(c)).unwrap(),
            _ => output.push(c),
        }
    }
    output.push('"');
    Ok(output)
}
