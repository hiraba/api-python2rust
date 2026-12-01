//! Extract names from a quoted SQL identifier.
//!
//! ```rust
//! use sqlparse_identifier::{identifier_names, Input};
//! let input: Input = serde_json::from_str(r##"{"identifier":"\"sales\".\"Order Items\" AS \"orders\""}"##)?;
//! let result = identifier_names(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["Order Items","sales","orders"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub identifier: String,
}

/// Supports one double-quoted name or a qualified pair, optionally followed by AS and a double-quoted alias. Returns real name, parent and alias.
pub fn identifier_names(
    input: &Input,
) -> Result<(String, Option<String>, Option<String>), &'static str> {
    use std::sync::LazyLock;
    static IDENT: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(
            r#"(?i)^\s*"([^"\r\n]+)"(?:\."([^"\r\n]+)")?(?:\s+AS\s+"([^"\r\n]+)")?\s*$"#,
        )
        .unwrap()
    });
    let caps = IDENT
        .captures(&input.identifier)
        .ok_or("expected a quoted SQL identifier")?;
    let first = caps[1].to_owned();
    let second = caps.get(2);
    let alias = caps.get(3).map(|m| m.as_str().to_owned());
    Ok(match second {
        Some(m) => (m.as_str().into(), Some(first), alias),
        None => (first, None, alias),
    })
}
