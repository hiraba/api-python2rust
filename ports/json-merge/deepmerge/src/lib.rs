//! Merge nested mappings and concatenate JSON lists.
//!
//! ```rust
//! use deepmerge_always::{combine, Input};
//! let input: Input = serde_json::from_str(r#"{"base":{"tags":["a"],"config":{"x":1}},"overlay":{"tags":["b"],"config":{"y":2}}}"#)?;
//! let result = combine(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"{"tags":["a","b"],"config":{"x":1,"y":2}}"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

use serde_json::Value;
fn merge(base: &mut Value, other: &Value) {
    match (base, other) {
        (Value::Object(a), Value::Object(b)) => {
            for (key, v) in b {
                if let Some(existing) = a.get_mut(key) {
                    merge(existing, v);
                } else {
                    a.insert(key.clone(), v.clone());
                }
            }
        }
        (Value::Array(a), Value::Array(b)) => a.extend_from_slice(b),
        (current, new) => current.clone_from(new),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub base: serde_json::Value,
    pub overlay: serde_json::Value,
}

/// Applies the default always_merger strategies to JSON data. Returns a new value and lets the right operand replace conflicting scalar or collection types.
pub fn combine(input: &Input) -> Result<serde_json::Value, &'static str> {
    let mut output = input.base.clone();
    merge(&mut output, &input.overlay);
    Ok(output)
}
