//! Quote Graphviz DOT identifiers.
//!
//! ```rust
//! use graphviz_dot_id::{quote_id, Input};
//! let input: Input = serde_json::from_str(r##"{"identifier":"New York"}"##)?;
//! let result = quote_id(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""\"New York\"""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub identifier: String,
}

/// Supports plain single-line identifiers, numeric literals, keywords, quoted text and HTML-like labels.
pub fn quote_id(input: &Input) -> Result<String, &'static str> {
    use std::sync::LazyLock;
    static ID: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(r"^(?:[A-Za-z_][A-Za-z0-9_]*|-?(?:\.[0-9]+|[0-9]+(?:\.[0-9]*)?))$")
            .unwrap()
    });
    let value = &input.identifier;
    if value.contains(['\r', '\n']) {
        return Err("expected a single line");
    }
    if (value.starts_with('<') && value.ends_with('>'))
        || (ID.is_match(value)
            && !["node", "edge", "graph", "digraph", "subgraph", "strict"]
                .contains(&value.to_ascii_lowercase().as_str()))
    {
        return Ok(value.clone());
    }
    let mut output = String::from("\"");
    let mut escaped = false;
    for c in value.chars() {
        if c == '"' && !escaped {
            output.push('\\');
        }
        output.push(c);
        escaped = c == '\\' && !escaped;
    }
    output.push('"');
    Ok(output)
}
