//! Merge nested configuration sections.
//!
//! ```rust
//! use traitlets_config::{merge_config, Input};
//! let input: Input = serde_json::from_str(r#"{"base":{"App":{"flags":{"a":1},"level":1}},"overlay":{"App":{"flags":{"b":2}}}}"#)?;
//! let result = merge_config(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"{"App":{"flags":{"b":2},"level":1}}"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

use serde_json::{Map, Value};
pub type Settings = Map<String, Value>;
fn check(map: &Settings) -> Result<(), &'static str> {
    for (k, v) in map {
        let c = k.bytes().next().ok_or("Empty configuration key")?;
        if c.is_ascii_uppercase() {
            check(v.as_object().ok_or("A section must be an object")?)?;
        } else if !c.is_ascii_lowercase() && c != b'_' {
            return Err("Expected a letter or underscore");
        }
    }
    Ok(())
}
fn merge(base: &mut Settings, overlay: &Settings) {
    for (key, value) in overlay {
        if key.as_bytes()[0].is_ascii_uppercase()
            && let Some(Value::Object(section)) = base.get_mut(key)
            && let Some(other) = value.as_object()
        {
            merge(section, other);
        } else {
            base.insert(key.clone(), value.clone());
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub base: Settings,
    pub overlay: Settings,
}

/// Class sections use capitalized ASCII keys and must contain objects. Ordinary options, including dictionary-valued options, are replaced as units. Use ASCII letter or underscore initial keys.
pub fn merge_config(input: &Input) -> Result<Settings, &'static str> {
    check(&input.base)?;
    check(&input.overlay)?;
    let mut merged = input.base.clone();
    merge(&mut merged, &input.overlay);
    Ok(merged)
}
