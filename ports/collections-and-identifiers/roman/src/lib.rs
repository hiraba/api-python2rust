//! Write Roman numerals.
//!
//! ```rust
//! use roman_numerals::{numerals, Input};
//! let input: Input = serde_json::from_str(r##"{"number":1994}"##)?;
//! let result = numerals(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""MCMXCIV""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub number: u16,
}

/// Supports integers from 0 to 4999, using N for zero and standard subtractive notation.
pub fn numerals(input: &Input) -> Result<String, &'static str> {
    if input.number > 4999 {
        return Err("number exceeds 4999");
    }
    if input.number == 0 {
        return Ok("N".into());
    }
    let mut n = input.number;
    let mut out = String::new();
    for (v, letters) in [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ] {
        while n >= v {
            out.push_str(letters);
            n -= v;
        }
    }
    Ok(out)
}
