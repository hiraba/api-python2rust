//! Load prefixed strings supplied by the caller into a nested configuration.
//!
//! ```rust
//! use flask_config::{from_prefixed_env, Input};
//! let input: Input = serde_json::from_str(r###"{"variables":{"FLASK_DB__PORT":"5432","FLASK_DEBUG":"true","IGNORED":"a"}}"###)?;
//! let result = from_prefixed_env(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;
use serde_json::{Map, Value};
use std::collections::BTreeMap;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub variables: BTreeMap<String, String>,
    pub prefix: Option<String>,
    #[serde(default)]
    pub initial: Map<String, Value>,
}
pub fn from_prefixed_env(input: &Input) -> Result<Map<String, Value>, &'static str> {
    let prefix = format!("{}_", input.prefix.as_deref().unwrap_or("FLASK"));
    let mut config = input.initial.clone();
    for (name, raw) in &input.variables {
        let Some(key) = name.strip_prefix(&prefix) else {
            continue;
        };
        let mut parent = &mut config;
        let mut segments = key.split("__").peekable();
        for _ in 0..64 {
            let Some(segment) = segments.next() else {
                break;
            };
            if segments.peek().is_none() {
                parent.insert(
                    segment.into(),
                    serde_json::from_str(raw).unwrap_or_else(|_| Value::String(raw.clone())),
                );
                break;
            }
            parent = parent
                .entry(segment)
                .or_insert_with(|| Value::Object(Map::new()))
                .as_object_mut()
                .ok_or("Nested key conflicts with a scalar")?;
        }
        if segments.next().is_some() {
            return Err("Configuration nesting exceeds 64 levels");
        }
    }
    Ok(config)
}
