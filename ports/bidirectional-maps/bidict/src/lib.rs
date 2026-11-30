//! Invert one-to-one string mappings.
//!
//! ```rust
//! use bidict_inverse::{inverse, Input};
//! let input: Input = serde_json::from_str(r#"{"mapping":{"de":"Berlin","jp":"Tokyo"}}"#)?;
//! let result = inverse(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#"{"Berlin":"de","Tokyo":"jp"}"#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub mapping: std::collections::BTreeMap<String, String>,
}

/// Accepts a JSON object of string values. Duplicate values produce a validation error.
pub fn inverse(input: &Input) -> Result<std::collections::BTreeMap<String, String>, &'static str> {
    let mut inverse = std::collections::BTreeMap::new();
    for (key, value) in &input.mapping {
        if inverse.insert(value.clone(), key.clone()).is_some() {
            return Err("Duplicate value in bidirectional map");
        }
    }
    Ok(inverse)
}
