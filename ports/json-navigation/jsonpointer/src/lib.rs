//! RFC 6901 lookup of JSON-valued members, with an optional fallback.
//!
//! ```rust
//! use jsonpointer_resolve::{resolve_pointer, Input};
//! let input: Input = serde_json::from_str(r###"{"document":{"a/b":[42]},"pointer":"/a~1b/0"}"###)?;
//! let result = resolve_pointer(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;
use serde_json::Value;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub document: Value,
    pub pointer: String,
    #[serde(default, deserialize_with = "present")]
    pub default: Option<Value>,
}
fn present<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Value>, D::Error> {
    Value::deserialize(d).map(Some)
}
pub fn resolve_pointer(i: &Input) -> Result<Value, &'static str> {
    if !i.pointer.is_empty() && !i.pointer.starts_with('/') {
        return Err("Pointer must start with /");
    }
    let mut chars = i.pointer.chars();
    while let Some(c) = chars.next() {
        if c == '~' && !matches!(chars.next(), Some('0' | '1')) {
            return Err("Invalid pointer escape");
        }
    }
    i.document
        .pointer(&i.pointer)
        .or(i.default.as_ref())
        .cloned()
        .ok_or("Pointer does not resolve")
}
