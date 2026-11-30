//! Expand dotenv placeholders using a supplied mapping.
//!
//! ```rust
//! use dotenv_expand::{expand, Input};
//! let input: Input = serde_json::from_str(r#"{"template":"${HOST:-localhost}:${PORT}","variables":{"PORT":"8000"}}"#)?;
//! let result = expand(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#""localhost:8000""#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

use regex::Regex;
use std::sync::LazyLock;
static VARIABLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\$\{([^}:]*)(?::-([^}]*))?\}").unwrap());

fn append(output: &mut String, piece: &str) -> Result<(), &'static str> {
    if output.len().saturating_add(piece.len()) > 2 * 1024 * 1024 {
        return Err("Expanded value exceeds 2 MiB");
    }
    output.push_str(piece);
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub template: String,
    pub variables: std::collections::BTreeMap<String, Option<String>>,
}

/// Resolves braced variables and :- defaults in one pass against the supplied mapping. The result is limited to 2 MiB.
pub fn expand(input: &Input) -> Result<String, &'static str> {
    let mut output = String::new();
    let mut start = 0;
    for captures in VARIABLE.captures_iter(&input.template) {
        let matched = captures.get(0).unwrap();
        let name = captures.get(1).unwrap().as_str();
        let replacement = match input.variables.get(name) {
            Some(value) => value.as_deref().unwrap_or(""),
            None => captures.get(2).map_or("", |v| v.as_str()),
        };
        append(&mut output, &input.template[start..matched.start()])?;
        append(&mut output, replacement)?;
        start = matched.end();
    }
    append(&mut output, &input.template[start..])?;
    Ok(output)
}
