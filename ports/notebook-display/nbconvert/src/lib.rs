//! Strip ANSI control sequences from captured output.
//!
//! ```rust
//! use nbconvert_strip_ansi::{strip_ansi, Input};
//! let input: Input = serde_json::from_str(r#"{"text":"\u001b[31mError\u001b[0m\n完了"}"#)?;
//! let result = strip_ansi(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""Error\n完了""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

use std::sync::LazyLock;
static ANSI: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(r"\x1b\[.*?[@-~]").unwrap());

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
}

/// Removes CSI sequences matched by the notebook export filter while retaining surrounding Unicode text and newlines.
pub fn strip_ansi(input: &Input) -> Result<String, &'static str> {
    Ok(ANSI.replace_all(&input.text, "").into_owned())
}
