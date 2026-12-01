//! Find the longest matching character prefix.
//!
//! ```rust
//! use pygtrie_longest_prefix::{longest_prefix, Input};
//! let input: Input = serde_json::from_str(r##"{"entries":{"tea":"drink","teapot":"object"},"text":"teapots"}"##)?;
//! let result = longest_prefix(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["teapot","object"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub entries: std::collections::BTreeMap<String, String>,
    pub text: String,
}

/// Returns the longest stored nonempty string key and its value, or null when there is no match.
pub fn longest_prefix(input: &Input) -> Result<Option<(String, String)>, &'static str> {
    if input.entries.contains_key("") {
        return Err("empty key");
    }
    Ok(input
        .entries
        .iter()
        .filter(|(k, _)| input.text.starts_with(k.as_str()))
        .max_by_key(|(k, _)| k.len())
        .map(|(k, v)| (k.clone(), v.clone())))
}
