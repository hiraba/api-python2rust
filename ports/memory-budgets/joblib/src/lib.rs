//! Convert memory-budget strings to bytes.
//!
//! ```rust
//! use joblib_memory::{memstr_to_bytes, Input};
//! let input: Input = serde_json::from_str(r#"{"text":"1.5M"}"#)?;
//! let result = memstr_to_bytes(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#"1572864"#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
}

/// Supports finite ASCII decimal numbers with K, M or G suffixes and signed 64-bit results. Fractional bytes truncate toward zero.
pub fn memstr_to_bytes(input: &Input) -> Result<i64, &'static str> {
    let mut chars = input.text.chars();
    let multiplier = match chars.next_back() {
        Some('K') => 1024.0,
        Some('M') => 1048576.0,
        Some('G') => 1073741824.0,
        _ => return Err("Expected K, M or G suffix"),
    };
    let bytes = chars
        .as_str()
        .trim()
        .parse::<f64>()
        .map_err(|_| "Invalid decimal quantity")?
        * multiplier;
    if !(-9223372036854775808.0..9223372036854775808.0).contains(&bytes) {
        return Err("Byte count outside i64 range");
    }
    Ok(bytes as i64)
}
