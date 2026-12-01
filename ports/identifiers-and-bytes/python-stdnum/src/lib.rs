//! Calculate a Luhn check digit.
//!
//! ```rust
//! use python_stdnum_luhn_digit::{luhn_digit, Input};
//! let input: Input = serde_json::from_str(r##"{"digits":"7992739871"}"##)?;
//! let result = luhn_digit(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""3""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub digits: String,
}

/// Accepts decimal digits and preserves leading zeros.
pub fn luhn_digit(input: &Input) -> Result<String, &'static str> {
    let mut total = 0u32;
    for (i, b) in input.digits.bytes().rev().enumerate() {
        if !b.is_ascii_digit() {
            return Err("expected decimal digits");
        }
        let mut v = u32::from(b - b'0');
        if i % 2 == 0 {
            v *= 2;
            if v > 9 {
                v -= 9;
            }
        }
        total = (total + v) % 10;
    }
    Ok(((10 - total) % 10).to_string())
}
