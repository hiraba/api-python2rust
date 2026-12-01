//! Resolve dotted paths in configuration trees.
//!
//! ```rust
//! use omegaconf_select::{select_value, Input};
//! let input: Input = serde_json::from_str(r##"{"config":{"train":{"sizes":[32,64]}},"path":"train.sizes.1","default":null}"##)?;
//! let result = select_value(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"64"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub config: serde_json::Value,
    pub path: String,
    pub default: serde_json::Value,
}

/// Selects plain JSON configuration values using dotted alphanumeric keys and signed list indices. Returns the supplied default for missing entries. Interpolation and structured configs are outside this API.
pub fn select_value(input: &Input) -> Result<serde_json::Value, &'static str> {
    let mut node = Some(&input.config);
    if !input.config.is_object() && !input.config.is_array() {
        return Err("expected a config object or list");
    }
    if !input.path.is_empty() {
        for key in input.path.split('.') {
            if key.is_empty()
                || !key
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_+-".contains(&b))
            {
                return Err("unsupported key");
            }
            node = match node {
                Some(serde_json::Value::Object(map)) => map.get(key),
                Some(serde_json::Value::Array(items)) => {
                    let digits = key.strip_prefix(['+', '-']).unwrap_or(key);
                    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                        return Err("expected an integer list index");
                    }
                    key.parse::<i128>().ok().and_then(|i| {
                        let index = if i < 0 { i + items.len() as i128 } else { i };
                        usize::try_from(index)
                            .ok()
                            .and_then(|index| items.get(index))
                    })
                }
                _ => None,
            };
        }
    }
    if node
        .and_then(|value| value.as_str())
        .is_some_and(|s| s == "???" || s.contains("${"))
    {
        return Err("expected a plain configuration value");
    }
    Ok(node.unwrap_or(&input.default).clone())
}
