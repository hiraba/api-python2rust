//! Count words with punctuation retained.
//!
//! ```rust
//! use textstat_word_count::{word_count, Input};
//! let input: Input = serde_json::from_str(r##"{"text":"tea, milk & bread"}"##)?;
//! let result = word_count(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"4"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
}

/// Counts whitespace-delimited tokens with textstat's removepunct option disabled.
pub fn word_count(input: &Input) -> Result<usize, &'static str> {
    Ok(input
        .text
        .split(|c: char| c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c))
        .filter(|s| !s.is_empty())
        .count())
}
