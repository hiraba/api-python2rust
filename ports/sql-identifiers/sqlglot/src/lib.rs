//! Quote multipart SQL identifiers by dialect.
//!
//! ```rust
//! use sqlglot_identifiers::{quote_name, Input};
//! let input: Input = serde_json::from_str(r#"{"parts":["sales","order details"],"dialect":"postgres"}"#)?;
//! let result = quote_name(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""\"sales\".\"order details\"""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Dialect {
    Postgres,
    Mysql,
    Tsql,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub parts: Vec<String>,
    pub dialect: Dialect,
}

/// Each array element is a literal nonempty identifier, including embedded quote characters. Supports PostgreSQL, MySQL and T-SQL.
pub fn quote_name(input: &Input) -> Result<String, &'static str> {
    if input.parts.is_empty() || input.parts.iter().any(String::is_empty) {
        return Err("Expected nonempty identifier parts");
    }
    let (left, right) = match input.dialect {
        Dialect::Postgres => ('"', '"'),
        Dialect::Mysql => ('`', '`'),
        Dialect::Tsql => ('[', ']'),
    };
    let escaped = format!("{right}{right}");
    Ok(input
        .parts
        .iter()
        .map(|p| format!("{left}{}{right}", p.replace(right, &escaped)))
        .collect::<Vec<_>>()
        .join("."))
}
