//! Apply title casing to lowercase English words.
//!
//! ```rust
//! use titlecase_words::{words, Input};
//! let input: Input = serde_json::from_str(r##"{"text":"a tale of two cities"}"##)?;
//! let result = words(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""A Tale of Two Cities""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
}

/// Handles lowercase ASCII words separated by single spaces, including first, last and internal small words.
pub fn words(input: &Input) -> Result<String, &'static str> {
    if input.text.is_empty() {
        return Ok(String::new());
    }
    let words: Vec<_> = input.text.split(' ').collect();
    let mut result = Vec::new();
    for (i, w) in words.iter().enumerate() {
        if w.is_empty() || !w.bytes().all(|c| c.is_ascii_lowercase()) {
            return Err("expected lowercase ASCII words");
        }
        let small = matches!(
            *w,
            "a" | "an"
                | "and"
                | "as"
                | "at"
                | "but"
                | "by"
                | "en"
                | "for"
                | "if"
                | "in"
                | "of"
                | "on"
                | "or"
                | "the"
                | "to"
                | "v"
                | "via"
                | "vs"
        );
        let mut s = w.to_string();
        if !small || i == 0 || i + 1 == words.len() {
            s[..1].make_ascii_uppercase();
        }
        result.push(s);
    }
    Ok(result.join(" "))
}
