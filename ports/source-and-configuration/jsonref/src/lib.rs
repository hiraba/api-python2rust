//! Resolve local JSON aliases.
//!
//! ```rust
//! use jsonref_local_alias::{local_alias, Input};
//! let input: Input = serde_json::from_str(r##"{"definitions":{"cup":{"$ref":"#/definitions/tea~1name"},"tea/name":"sencha"},"key":"cup"}"##)?;
//! let result = local_alias(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""sencha""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub definitions: std::collections::BTreeMap<String, serde_json::Value>,
    pub key: String,
}

/// Follows chains of local references into a named definitions map, returning a scalar leaf. Supports RFC 6901 escapes in a key.
pub fn local_alias(input: &Input) -> Result<serde_json::Value, &'static str> {
    let mut key = input.key.clone();
    let mut seen = std::collections::BTreeSet::new();
    loop {
        if !seen.insert(key.clone()) {
            return Err("reference cycle");
        }
        let v = input.definitions.get(&key).ok_or("missing definition")?;
        if let Some(m) = v.as_object() {
            let path = m
                .get("$ref")
                .and_then(|r| r.as_str())
                .filter(|_| m.len() == 1)
                .and_then(|r| r.strip_prefix("#/definitions/"))
                .ok_or("expected a local reference")?;
            if path.contains('/') || path.contains('%') {
                return Err("expected a single unencoded pointer segment");
            }
            key = path.replace("~1", "/").replace("~0", "~");
        } else if v.is_array() {
            return Err("expected scalar or reference");
        } else {
            return Ok(v.clone());
        }
    }
}
