//! Compute changes between string maps.
//!
//! ```rust
//! use dictdiffer_map_operations::{map_operations, Input};
//! let input: Input = serde_json::from_str(r##"{"before":{"a":"1","b":"2"},"after":{"b":"3","c":"4"}}"##)?;
//! let result = map_operations(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[["change","b",["2","3"]],["add","",[["c","4"]]],["remove","",[["a","1"]]]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub before: std::collections::BTreeMap<String, String>,
    pub after: std::collections::BTreeMap<String, String>,
}

/// Returns key-sorted change, add and remove entries for flat maps with simple keys.
pub fn map_operations(input: &Input) -> Result<serde_json::Value, &'static str> {
    use serde_json::json;
    let mut changes = Vec::new();
    let mut added = Vec::new();
    let mut removed = Vec::new();
    for k in input.before.keys().chain(input.after.keys()) {
        if k.is_empty() || k.contains('.') {
            return Err("expected simple key");
        }
    }
    for (k, v) in &input.before {
        match input.after.get(k) {
            Some(n) if n != v => changes.push(json!(["change", k, [v, n]])),
            None => removed.push(json!([k, v])),
            _ => {}
        }
    }
    for (k, v) in &input.after {
        if !input.before.contains_key(k) {
            added.push(json!([k, v]));
        }
    }
    if !added.is_empty() {
        changes.push(json!(["add", "", added]));
    }
    if !removed.is_empty() {
        changes.push(json!(["remove", "", removed]));
    }
    Ok(json!(changes))
}
