//! Look up every value for a repeated key.
//!
//! ```rust
//! use multidict_values::{getall, Input};
//! let input: Input = serde_json::from_str(r#"{"pairs":[["tag","red"],["Tag","x"],["tag","blue"]],"key":"tag"}"#)?;
//! let result = getall(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#"["red","blue"]"#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub pairs: Vec<(String, String)>,
    pub key: String,
}

/// Case-sensitive UTF-8 string pairs retain insertion order. Missing keys use an empty list as the supplied default.
pub fn getall(input: &Input) -> Result<Vec<String>, &'static str> {
    Ok(input
        .pairs
        .iter()
        .filter(|(key, _)| key == &input.key)
        .map(|(_, value)| value.clone())
        .collect())
}
