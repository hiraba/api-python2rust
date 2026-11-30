//! Tokenize lines of unified and context diffs.
//!
//! ```rust
//! use pygments_diff::{tokenize, Input};
//! let input: Input = serde_json::from_str(r#"{"lines":["@@ -1 +1 @@","-old","+new"]}"#)?;
//! let result = tokenize(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#"[["Token.Generic.Subheading","@@ -1 +1 @@"],["Token.Text.Whitespace","\n"],["Token.Generic.Deleted","-old"],["Token.Text.Whitespace","\n"],["Token.Generic.Inserted","+new"],["Token.Text.Whitespace","\n"]]"#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

use regex::Regex;
use std::sync::LazyLock;
static RANGE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\d(?:,\d+)?[acd]\d+(?:,\d+)?$").unwrap());

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub lines: Vec<String>,
}

/// Each input string is one line without a line terminator. Returns token type and text pairs, including the appended LF after each line.
pub fn tokenize(input: &Input) -> Result<Vec<(&'static str, String)>, &'static str> {
    let mut tokens = Vec::new();
    for line in &input.lines {
        if line.contains(['\n', '\r']) {
            return Err("Pass individual lines without line terminators");
        }
        let (kind, value) = if let Some(context) = line.strip_prefix(' ') {
            tokens.push(("Token.Text.Whitespace", " ".to_string()));
            ("Token.Text", context)
        } else {
            let kind = if line.starts_with('!') || line == "---" {
                "Token.Generic.Strong"
            } else if line.starts_with('-') || line.starts_with("< ") {
                "Token.Generic.Deleted"
            } else if line.starts_with('+') || line.starts_with("> ") {
                "Token.Generic.Inserted"
            } else if line.starts_with('@') || RANGE.is_match(line) {
                "Token.Generic.Subheading"
            } else if line.starts_with("Index")
                || line.starts_with("index")
                || line.starts_with("diff")
                || line.starts_with('=')
            {
                "Token.Generic.Heading"
            } else {
                "Token.Text"
            };
            (kind, line.as_str())
        };
        if !value.is_empty() {
            tokens.push((kind, value.to_owned()));
        }
        tokens.push(("Token.Text.Whitespace", "\n".to_owned()));
    }
    Ok(tokens)
}
