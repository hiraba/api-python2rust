//! Look up nested dictionary values.
//!
//! ```rust
//! use python_box_dotted_value::{dotted_value, Input};
//! let input: Input = serde_json::from_str(r##"{"document":{"tea":{"color":"green","tags":["hot"]}},"path":"tea.color"}"##)?;
//! let result = dotted_value(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""green""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub document: serde_json::Value,
    pub path: String,
}

/// Uses dotted object keys with box_dots enabled. Each path segment must be a nonempty object key without a literal dot.
pub fn dotted_value(input: &Input) -> Result<serde_json::Value, &'static str> {
    let mut curr = &input.document;
    for part in input.path.split('.') {
        let map = curr.as_object().ok_or("expected an object")?;
        if part.is_empty() || map.keys().any(|k| k.contains('.')) {
            return Err("expected unambiguous object keys");
        }
        curr = map.get(part).ok_or("key not found")?;
    }
    Ok(curr.clone())
}
