//! Resolve WHATWG encoding labels.
//!
//! ```rust
//! use webencodings_label::{label, Input};
//! let input: Input = serde_json::from_str(r##"{"label":" latin1 "}"##)?;
//! let result = label(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""windows-1252""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

mod labels;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub label: String,
}

/// Trims ASCII whitespace and resolves labels case-insensitively to canonical encoding names. Unknown labels return null.
pub fn label(input: &Input) -> Result<Option<String>, &'static str> {
    let key = input
        .label
        .trim_matches(['\t', '\n', '\x0c', '\r', ' '])
        .to_ascii_lowercase();
    Ok(labels::LABELS
        .binary_search_by_key(&key.as_str(), |&(k, _)| k)
        .ok()
        .map(|i| labels::LABELS[i].1.to_owned()))
}
