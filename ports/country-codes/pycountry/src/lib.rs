//! Look up an ISO 3166 country name.
//!
//! ```rust
//! use pycountry_country_name::{country_name, Input};
//! let input: Input = serde_json::from_str(r##"{"code":"jpn"}"##)?;
//! let result = country_name(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""Japan""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

include!("countries.rs");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub code: String,
}

/// Looks up English country names by alpha-2, alpha-3 or three-digit numeric code in the pinned reference database.
pub fn country_name(input: &Input) -> Result<Option<&'static str>, &'static str> {
    let key = input.code.to_ascii_uppercase();
    Ok(CODES
        .binary_search_by_key(&key.as_str(), |&(k, _)| k)
        .ok()
        .map(|i| CODES[i].1))
}
