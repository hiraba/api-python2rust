//! Normalize URI percent escapes.
//!
//! ```rust
//! use rfc3986_normalize_escapes::{normalize_escapes, Input};
//! let input: Input = serde_json::from_str(r##"{"value":"/%e9%9b%aa?a=%2f"}"##)?;
//! let result = normalize_escapes(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""/%E9%9B%AA?a=%2F""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub value: String,
}

/// Uppercases hexadecimal digits in complete escapes and preserves all other characters.
pub fn normalize_escapes(input: &Input) -> Result<String, &'static str> {
    let mut bytes = input.value.as_bytes().to_vec();
    let mut i = 0;
    while i + 2 < bytes.len() {
        if bytes[i] == b'%' && bytes[i + 1].is_ascii_hexdigit() && bytes[i + 2].is_ascii_hexdigit()
        {
            bytes[i + 1..=i + 2].make_ascii_uppercase();
            i += 3;
        } else {
            i += 1;
        }
    }
    Ok(String::from_utf8(bytes).unwrap())
}
