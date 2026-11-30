//! Convert class names and acronyms to snake case.
//!
//! ```rust
//! use inflection_underscore::{underscore, Input};
//! let input: Input = serde_json::from_str(r#"{"word":"HTTPServer2Port"}"#)?;
//! let result = underscore(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#""http_server2_port""#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

use regex::Regex;
use std::sync::LazyLock;
static ACRONYM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([A-Z]+)([A-Z][a-z])").unwrap());
static BOUNDARY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([a-z\d])([A-Z])").unwrap());

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub word: String,
}

/// Handles Unicode decimal digits, ASCII case boundaries, hyphens and Unicode lowercasing.
pub fn underscore(input: &Input) -> Result<String, &'static str> {
    let separated = ACRONYM.replace_all(&input.word, "${1}_${2}");
    let separated = BOUNDARY.replace_all(&separated, "${1}_${2}");
    Ok(separated.replace('-', "_").to_lowercase())
}
