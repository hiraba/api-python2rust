//! Convert hiragana to katakana.
//!
//! ```rust
//! use jaconv_katakana::{katakana, Input};
//! let input: Input = serde_json::from_str(r##"{"text":"おちゃとコーヒー","ignore":"と"}"##)?;
//! let result = katakana(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""オチャとコーヒー""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
    pub ignore: String,
}

/// Converts hiragana letters and iteration marks, preserving caller-specified exceptions.
pub fn katakana(input: &Input) -> Result<String, &'static str> {
    let skip: std::collections::HashSet<char> = input.ignore.chars().collect();
    Ok(input
        .text
        .chars()
        .map(|c| {
            if matches!(c, 'ぁ'..='ゖ' | 'ゝ' | 'ゞ') && !skip.contains(&c) {
                char::from_u32(c as u32 + 96).unwrap()
            } else {
                c
            }
        })
        .collect())
}
