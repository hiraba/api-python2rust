//! Collect JSON values at an ijson prefix.
//!
//! ```rust
//! use ijson_items::{select_items, Input};
//! let input: Input = serde_json::from_str(r##"{"document":{"books":[{"name":"Rust"},{"name":"Python"}]},"prefix":"books.item.name"}"##)?;
//! let result = select_items(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["Rust","Python"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub document: serde_json::Value,
    pub prefix: String,
}

/// Takes a decoded JSON document. Dotted components visit object keys and the item component iterates array elements. An empty prefix selects the root. Use keys without dots or empty names.
pub fn select_items(input: &Input) -> Result<Vec<serde_json::Value>, &'static str> {
    let mut nodes = vec![&input.document];
    if !input.prefix.is_empty() {
        for key in input.prefix.split('.') {
            if key.is_empty() {
                return Err("empty path component");
            }
            let mut next = Vec::new();
            for node in nodes {
                match node {
                    serde_json::Value::Object(map) => next.extend(map.get(key)),
                    serde_json::Value::Array(items) if key == "item" => next.extend(items),
                    _ => {}
                }
            }
            nodes = next;
        }
    }
    Ok(nodes.into_iter().cloned().collect())
}
