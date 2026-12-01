//! Normalize curly quotes and line breaks.
//!
//! ```rust
//! use ftfy_typography::{normalize_text, Input};
//! let input: Input = serde_json::from_str(r##"{"text":"“hello”\r\nworld"}"##)?;
//! let result = normalize_text(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""\"hello\"\nworld""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
}

/// Applies uncurl_quotes followed by fix_line_breaks to Unicode text.
pub fn normalize_text(input: &Input) -> Result<String, &'static str> {
    let text = input.text.replace("\r\n", "\n");
    Ok(text
        .chars()
        .map(|c| match c {
            '\u{02bc}' | '\u{2018}'..='\u{201b}' => '\'',
            '\u{201c}'..='\u{201f}' => '"',
            '\r' | '\u{0085}' | '\u{2028}' | '\u{2029}' => '\n',
            _ => c,
        })
        .collect())
}
