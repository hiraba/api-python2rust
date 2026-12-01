//! Compare string-valued configuration maps.
//!
//! ```rust
//! use deepdiff_string_map::{map_diff, Input};
//! let input: Input = serde_json::from_str(r##"{"before":{"mode":"dev","region":"jp"},"after":{"mode":"prod","lang":"ja"}}"##)?;
//! let result = map_diff(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"{"dictionary_item_added":{"root['lang']":"ja"},"dictionary_item_removed":{"root['region']":"jp"},"values_changed":{"root['mode']":{"new_value":"prod","old_value":"dev"}}}"##)?;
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

/// Emits DeepDiff verbose-level-2 additions, removals and value changes. Supports single-line string values and keys made of ASCII letters, digits, spaces, dashes and underscores.
pub fn map_diff(input: &Input) -> Result<serde_json::Value, &'static str> {
    use serde_json::{Map, Value, json};
    let mut added = Map::new();
    let mut removed = Map::new();
    let mut changed = Map::new();
    for (key, value) in input.before.iter().chain(&input.after) {
        if !key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b" _-".contains(&b))
            || value.contains(['\r', '\n'])
        {
            return Err("unsupported key or multiline value");
        }
    }
    let common = input
        .before
        .keys()
        .filter(|key| input.after.contains_key(*key))
        .count();
    let union = input.before.len() + input.after.len() - common;
    // DeepDiff reports a replacement of the entire dictionary below 33% key overlap.
    if union > 1 && (common as f64) / (union as f64) < 0.33 {
        return Ok(
            json!({"values_changed":{"root":{"old_value":input.before,"new_value":input.after}}}),
        );
    }
    for (key, old) in &input.before {
        let path = format!("root['{key}']");
        match input.after.get(key) {
            None => {
                removed.insert(path, json!(old));
            }
            Some(new) if new != old => {
                changed.insert(path, json!({"old_value":old,"new_value":new}));
            }
            _ => {}
        }
    }
    for (key, new) in &input.after {
        if !input.before.contains_key(key) {
            added.insert(format!("root['{key}']"), json!(new));
        }
    }
    let mut diff = Map::new();
    for (name, map) in [
        ("dictionary_item_added", added),
        ("dictionary_item_removed", removed),
        ("values_changed", changed),
    ] {
        if !map.is_empty() {
            diff.insert(name.into(), Value::Object(map));
        }
    }
    Ok(Value::Object(diff))
}
