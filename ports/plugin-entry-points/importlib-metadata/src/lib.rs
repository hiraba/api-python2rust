//! Split a Python entry point into its components.
//!
//! ```rust
//! use entrypoint_components::{components, Input};
//! let input: Input = serde_json::from_str(r##"{"value":"demo.main:App.run [web, cli]"}"##)?;
//! let result = components(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["demo.main","App.run",["web","cli"]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub value: String,
}

/// Accepts dotted ASCII identifiers and optional comma-separated alphanumeric extras.
pub fn components(input: &Input) -> Result<serde_json::Value, &'static str> {
    use std::sync::LazyLock;
    static EP: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(r"^\s*([A-Za-z_]\w*(?:\.[A-Za-z_]\w*)*)(?:\s*:\s*([A-Za-z_]\w*(?:\.[A-Za-z_]\w*)*))?(?:\s*\[\s*([A-Za-z0-9_]+(?:\s*,\s*[A-Za-z0-9_]+)*)\s*\])?\s*$").unwrap()
    });
    if !input.value.is_ascii() {
        return Err("expected ASCII entry point");
    }
    let m = EP.captures(&input.value).ok_or("invalid entry point")?;
    let extras: Vec<_> = m
        .get(3)
        .into_iter()
        .flat_map(|v| v.as_str().split(',').map(str::trim))
        .collect();
    Ok(serde_json::json!([
        &m[1],
        m.get(2).map(|v| v.as_str()),
        extras
    ]))
}
