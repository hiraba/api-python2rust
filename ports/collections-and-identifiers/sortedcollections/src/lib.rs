//! Order dictionary entries by value.
//!
//! ```rust
//! use sortedcollections_value_order::{value_order, Input};
//! let input: Input = serde_json::from_str(r##"{"items":[["tea",3],["water",1],["milk",2]]}"##)?;
//! let result = value_order(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[["water",1],["milk",2],["tea",3]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub items: Vec<(String, i64)>,
}

/// Accepts unique keys and integer values in insertion order. Entries with equal values retain their insertion order.
pub fn value_order(input: &Input) -> Result<Vec<(String, i64)>, &'static str> {
    let mut seen = std::collections::BTreeSet::new();
    if input.items.iter().any(|(k, _)| !seen.insert(k)) {
        return Err("expected unique keys");
    }
    let mut out = input.items.clone();
    out.sort_by_key(|(_, v)| *v);
    Ok(out)
}
