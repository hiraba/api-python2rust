//! Expand Google API resource names.
//!
//! ```rust
//! use google_resource_path::{expand_path, Input};
//! let input: Input = serde_json::from_str(r##"{"template":"projects/{project}/locations/*","named":{"project":"demo"},"positional":["east"]}"##)?;
//! let result = expand_path(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""projects/demo/locations/east""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub template: String,
    pub named: std::collections::BTreeMap<String, String>,
    pub positional: Vec<String>,
}

/// Substitutes named placeholders such as {project} and positional * or ** placeholders. Supports simple slash-separated templates with nonempty components.
pub fn expand_path(input: &Input) -> Result<String, &'static str> {
    let mut positions = input.positional.iter();
    let mut parts = Vec::new();
    for part in input.template.split('/') {
        if part.is_empty() {
            return Err("empty path component");
        }
        let value = if matches!(part, "*" | "**") {
            positions.next().ok_or("missing positional value")?.as_str()
        } else if let Some(key) = part.strip_prefix('{').and_then(|p| p.strip_suffix('}')) {
            if key.is_empty() || !key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
                return Err("unsupported named placeholder");
            }
            input.named.get(key).ok_or("missing named value")?.as_str()
        } else {
            if part.contains(['{', '}', '*']) {
                return Err("unsupported template component");
            }
            part
        };
        if value
            .split('/')
            .any(|segment| segment.is_empty() || matches!(segment, "." | ".."))
            || (part != "**" && value.contains('/'))
        {
            return Err("expected a resource name segment");
        }
        parts.push(value);
    }
    Ok(parts.join("/"))
}
