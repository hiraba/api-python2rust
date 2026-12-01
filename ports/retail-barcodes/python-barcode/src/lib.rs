//! Calculate the EAN-13 check digit.
//!
//! ```rust
//! use barcode_ean13::{ean13, Input};
//! let input: Input = serde_json::from_str(r##"{"digits":"400638133393"}"##)?;
//! let result = ean13(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""4006381333931""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub digits: String,
}

/// Accepts 12 ASCII digits or a 13-digit code whose final digit is recomputed.
pub fn ean13(input: &Input) -> Result<String, &'static str> {
    let digits = &input.digits;
    if !(12..=13).contains(&digits.len()) || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err("expected 12 or 13 decimal digits");
    }
    let prefix = &digits[..12];
    let sum: u32 = prefix
        .bytes()
        .enumerate()
        .map(|(i, b)| u32::from(b - b'0') * if i % 2 == 0 { 1 } else { 3 })
        .sum();
    Ok(format!("{prefix}{}", (10 - sum % 10) % 10))
}
