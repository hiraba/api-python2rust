//! Normalize parameterized test names.
//!
//! ```rust
//! use parameterized_test_name::{test_name, Input};
//! let input: Input = serde_json::from_str(r##"{"value":"size=3 / 日本語"}"##)?;
//! let result = test_name(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""size_3_""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub value: String,
}

/// Collapses runs of characters outside ASCII letters, digits and underscore to one underscore.
pub fn test_name(input: &Input) -> Result<String, &'static str> {
    let mut out = String::new();
    let mut gap = false;
    for c in input.value.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            gap = false;
            out.push(c);
        } else if !gap {
            out.push('_');
            gap = true;
        }
    }
    Ok(out)
}
