//! Remove Unicode category C characters.
//!
//! ```rust
//! use sacremoses_remove_controls::{remove_controls, Input};
//! let input: Input = serde_json::from_str(r##"{"text":"A\u0000B​雪\tC"}"##)?;
//! let result = remove_controls(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""AB雪C""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
}

/// Removes control, format, private-use and unassigned characters for text normalization.
pub fn remove_controls(input: &Input) -> Result<String, &'static str> {
    use std::sync::LazyLock;
    static CONTROL: LazyLock<regex::Regex> =
        LazyLock::new(|| regex::Regex::new(r"\p{C}+").unwrap());
    Ok(CONTROL.replace_all(&input.text, "").into_owned())
}
