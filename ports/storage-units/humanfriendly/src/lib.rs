//! Parse decimal and binary storage sizes.
//!
//! ```rust
//! use humanfriendly_bytes::{parse_bytes, Input};
//! let input: Input = serde_json::from_str(r##"{"size":"1.5 MiB","binary":false}"##)?;
//! let result = parse_bytes(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"1572864"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub size: String,
    pub binary: bool,
}

/// Accepts nonnegative decimal numbers and abbreviated B, KB–PB or KiB–PiB units case-insensitively. The binary flag selects the base for ambiguous units. Results are limited to 2^53 bytes.
pub fn parse_bytes(input: &Input) -> Result<u64, &'static str> {
    use std::sync::LazyLock;
    static SIZE: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(r"(?i)^\s*([0-9]+(?:\.[0-9]+)?)\s*(b|[kmgtp]i?b)?\s*$").unwrap()
    });
    let caps = SIZE.captures(&input.size).ok_or("invalid size")?;
    let amount: f64 = caps[1].parse().map_err(|_| "invalid number")?;
    let unit = caps.get(2).map_or("", |v| v.as_str()).to_ascii_lowercase();
    let power = match unit.bytes().next() {
        Some(b'k') => 1,
        Some(b'm') => 2,
        Some(b'g') => 3,
        Some(b't') => 4,
        Some(b'p') => 5,
        _ => 0,
    };
    let base: f64 = if input.binary || unit.contains('i') {
        1024.0
    } else {
        1000.0
    };
    let bytes = amount * base.powi(power);
    if bytes > 9_007_199_254_740_992.0 {
        return Err("result exceeds 2^53 bytes");
    }
    Ok(bytes as u64)
}
