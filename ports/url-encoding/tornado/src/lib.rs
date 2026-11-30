//! Encode UTF-8 query components.
//!
//! ```rust
//! use tornado_url_escape::{url_escape, Input};
//! let input: Input = serde_json::from_str(r#"{"value":"a/b c+東京","plus":true}"#)?;
//! let result = url_escape(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#""a%2Fb+c%2B%E6%9D%B1%E4%BA%AC""#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub value: String,
    pub plus: bool,
}

/// With plus enabled, spaces become + and slashes are encoded. With plus disabled, slashes are preserved and spaces become %20.
pub fn url_escape(input: &Input) -> Result<String, &'static str> {
    use std::fmt::Write;
    let mut escaped = String::new();
    for byte in input.value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) || (!input.plus && byte == b'/')
        {
            escaped.push(char::from(byte));
        } else if input.plus && byte == b' ' {
            escaped.push('+');
        } else {
            write!(escaped, "%{byte:02X}").unwrap();
        }
    }
    Ok(escaped)
}
