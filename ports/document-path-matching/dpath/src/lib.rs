//! Find JSON values by a segment pattern.
//!
//! ```rust
//! use dpath_search::{search, Input};
//! let input: Input = serde_json::from_str(r##"{"document":{"a":{"id":2},"b":{"id":4}},"pattern":"*/id"}"##)?;
//! let result = search(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[["a/id",2],["b/id",4]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub document: serde_json::Value,
    pub pattern: String,
}

/// Matches exact object keys or * per segment. Returns path/value pairs sorted by path for object trees.
pub fn search(input: &Input) -> Result<Vec<(String, serde_json::Value)>, &'static str> {
    if !input.document.is_object() {
        return Err("expected an object");
    }
    let mut nodes = vec![(String::new(), &input.document)];
    for part in input.pattern.split('/') {
        if part.is_empty() || part != "*" && part.contains(['*', '?', '[', ']']) {
            return Err("unsupported pattern");
        }
        let mut next = Vec::new();
        for (prefix, node) in nodes {
            if node.is_array() {
                return Err("expected object tree");
            }
            if let Some(map) = node.as_object() {
                for (k, v) in map {
                    if k.is_empty() || k.contains('/') {
                        return Err("unsupported key");
                    }
                    if part == "*" || part == k {
                        next.push((
                            if prefix.is_empty() {
                                k.clone()
                            } else {
                                format!("{prefix}/{k}")
                            },
                            v,
                        ));
                    }
                }
            }
        }
        nodes = next;
    }
    nodes.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(nodes.into_iter().map(|(k, v)| (k, v.clone())).collect())
}
