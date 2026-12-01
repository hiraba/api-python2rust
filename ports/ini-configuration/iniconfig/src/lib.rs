//! Read sectioned INI configuration.
//!
//! ```rust
//! use iniconfig_sections::{sections, Input};
//! let input: Input = serde_json::from_str(r##"{"text":"[build]\nJobs=4\n[metadata]\nname: demo"}"##)?;
//! let result = sections(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"{"build":{"Jobs":"4"},"metadata":{"name":"demo"}}"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
}

/// Supports section headers, whole-line comments and single-line key/value assignments with = or :. Preserves key case.
pub fn sections(input: &Input) -> Result<serde_json::Value, &'static str> {
    use serde_json::{Map, Value};
    let mut sections = Map::new();
    let mut name = None;
    for raw in input.text.lines() {
        let s = raw.trim();
        if s.is_empty() || s.starts_with([';', '#']) {
            continue;
        }
        if s.starts_with('[') {
            let key = s
                .strip_prefix('[')
                .and_then(|v| v.strip_suffix(']'))
                .filter(|v| !v.is_empty() && *v == v.trim())
                .ok_or("invalid section")?;
            if sections
                .insert(key.to_owned(), Value::Object(Map::new()))
                .is_some()
            {
                return Err("duplicate section");
            }
            name = Some(key);
            continue;
        }
        if raw.starts_with(char::is_whitespace) {
            return Err("continuation lines are outside this API");
        }
        let map = name
            .and_then(|k| sections.get_mut(k))
            .and_then(Value::as_object_mut)
            .ok_or("section required")?;
        let (k, v) = s.split_once(['=', ':']).ok_or("expected assignment")?;
        if k.trim().is_empty()
            || map
                .insert(k.trim().into(), Value::String(v.trim().into()))
                .is_some()
        {
            return Err("invalid or duplicate key");
        }
    }
    Ok(Value::Object(sections))
}
