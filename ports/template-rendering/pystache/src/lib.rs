//! Render escaped and raw Mustache variables.
//!
//! ```rust
//! use pystache_interpolate::{interpolate, Input};
//! let input: Input = serde_json::from_str(r##"{"template":"Hello {{ name }} / {{{name}}}","values":{"name":"<Ada>"}}"##)?;
//! let result = interpolate(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""Hello &lt;Ada&gt; / <Ada>""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub template: String,
    pub values: std::collections::BTreeMap<String, String>,
}

/// Handles flat named string variables, triple braces and missing keys. Other tag types are rejected.
pub fn interpolate(input: &Input) -> Result<String, &'static str> {
    let mut text = input.template.as_str();
    let mut out = String::new();
    while let Some((before, tail)) = text.split_once("{{") {
        out.push_str(before);
        let raw = tail.starts_with('{');
        let tail = if raw { &tail[1..] } else { tail };
        let (key, after) = tail
            .split_once(if raw { "}}}" } else { "}}" })
            .ok_or("unclosed tag")?;
        let key = key.trim();
        if key.is_empty() || !key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
            return Err("expected a variable name");
        }
        if let Some(value) = input.values.get(key) {
            if raw {
                out.push_str(value);
            } else {
                for c in value.chars() {
                    match c {
                        '&' => out.push_str("&amp;"),
                        '<' => out.push_str("&lt;"),
                        '>' => out.push_str("&gt;"),
                        '"' => out.push_str("&quot;"),
                        '\'' => out.push_str("&#x27;"),
                        _ => out.push(c),
                    }
                }
            }
        }
        text = after;
    }
    out.push_str(text);
    Ok(out)
}
