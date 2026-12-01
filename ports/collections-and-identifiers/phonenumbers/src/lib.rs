//! Format structured phone numbers as E.164.
//!
//! ```rust
//! use phonenumbers_e164::{e164, Input};
//! let input: Input = serde_json::from_str(r##"{"country":39,"national":"0212345678"}"##)?;
//! let result = e164(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""+390212345678""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub country: u16,
    pub national: String,
}

/// Accepts a nonzero calling code and national digits including significant leading zeros. Formats up to 15 digits without performing numbering-plan validation.
pub fn e164(input: &Input) -> Result<String, &'static str> {
    let s = &input.national;
    if !(1..=999).contains(&input.country)
        || s.is_empty()
        || !s.bytes().all(|b| b.is_ascii_digit())
        || s.len() + input.country.to_string().len() > 15
    {
        return Err("invalid structured number");
    }
    Ok(format!("+{}{s}", input.country))
}
