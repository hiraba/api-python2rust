//! Split an interactive input line into command parts.
//!
//! ```rust
//! use ipython_split_input::{split_input, Input};
//! let input: Input = serde_json::from_str(r#"{"line":"  ?%timeit data.sum()"}"#)?;
//! let result = split_input(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["  ","?","%timeit"," data.sum()"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

use std::sync::LazyLock;
static LINE: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(
        r"^([\s\x1c-\x1f]*)([,;/%]|!!?|\?\??)?[\s\x1c-\x1f]*(%{0,2}[\p{L}\p{N}_.*]*)(.*)$",
    )
    .unwrap()
});

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub line: String,
}

/// Accepts one line of Unicode input and preserves spacing in the remainder. Splitting does not execute the command.
pub fn split_input(input: &Input) -> Result<[String; 4], &'static str> {
    if input.line.contains(['\n', '\r']) {
        return Err("Expected one input line");
    }
    let matches = LINE.captures(&input.line).ok_or("Invalid line")?;
    Ok(std::array::from_fn(|i| {
        matches.get(i + 1).map_or("", |m| m.as_str()).to_owned()
    }))
}
