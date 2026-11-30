//! Resolve explicit keys and array indices in JSON.
//!
//! ```rust
//! use glom_path::{lookup, Input};
//! let input: Input = serde_json::from_str(r#"{"data":{"a.b":[10,20]},"path":["a.b",-1]}"#)?;
//! let result = lookup(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"20"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(untagged)]
pub enum Segment {
    Key(String),
    Index(i64),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub data: serde_json::Value,
    pub path: Vec<Segment>,
}

/// Each path segment is a literal object key or a signed integer array index. Negative indices count backward. An empty path returns the input.
pub fn lookup(input: &Input) -> Result<serde_json::Value, &'static str> {
    let mut current = &input.data;
    for segment in &input.path {
        current = match segment {
            Segment::Key(key) => current.as_object().and_then(|m| m.get(key)),
            Segment::Index(i) => current.as_array().and_then(|v| {
                let idx = if *i < 0 {
                    v.len().checked_sub(i.unsigned_abs().try_into().ok()?)?
                } else {
                    usize::try_from(*i).ok()?
                };
                v.get(idx)
            }),
        }
        .ok_or("Path does not resolve")?;
    }
    Ok(current.clone())
}
