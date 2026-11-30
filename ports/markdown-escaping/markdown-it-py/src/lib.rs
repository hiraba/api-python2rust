//! Escape text for Markdown HTML output.
//!
//! ```rust
//! use markdown_it_escape::{escape_html, Input};
//! let input: Input = serde_json::from_str(r#"{"text":"a & <b title=\"x\">"}"#)?;
//! let result = escape_html(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#""a &amp; &lt;b title=&quot;x&quot;&gt;""#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
}

/// Escapes ampersands, angle brackets and double quotes in text. Existing entities are escaped again.
pub fn escape_html(input: &Input) -> Result<String, &'static str> {
    Ok(input
        .text
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;"))
}
