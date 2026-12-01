//! Find documents by a nested string field.
//!
//! ```rust
//! use tinydb_field_search::{search_field, Input};
//! let input: Input = serde_json::from_str(r##"{"documents":[{"user":{"city":"Kyoto"}},{"user":{"city":"Tokyo"}}],"path":["user","city"],"value":"Kyoto"}"##)?;
//! let result = search_field(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[{"user":{"city":"Kyoto"}}]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub documents: Vec<serde_json::Value>,
    pub path: Vec<String>,
    pub value: String,
}

/// Traverses named object keys and returns matching documents in insertion order, including duplicates.
pub fn search_field(input: &Input) -> Result<Vec<&serde_json::Value>, &'static str> {
    if input.path.is_empty() {
        return Err("expected at least one field name");
    }
    let mut matches = Vec::new();
    for document in &input.documents {
        if !document.is_object() {
            return Err("each document must be an object");
        }
        let value = input
            .path
            .iter()
            .try_fold(document, |node, key| node.get(key));
        if value.and_then(serde_json::Value::as_str) == Some(&input.value) {
            matches.push(document);
        }
    }
    Ok(matches)
}
