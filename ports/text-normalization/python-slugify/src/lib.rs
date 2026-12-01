//! Build ASCII word slugs.
//!
//! ```rust
//! use slugify_ascii_words::{ascii_words, Input};
//! let input: Input = serde_json::from_str(r##"{"text":"The  Quick -- Brown Fox","stopwords":["the"],"max_length":12}"##)?;
//! let result = ascii_words(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""quick-brown""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
    pub stopwords: Vec<String>,
    pub max_length: usize,
}

/// Accepts ASCII letters, digits, whitespace and hyphens, with lowercasing, stopwords and a maximum character length.
pub fn ascii_words(input: &Input) -> Result<String, &'static str> {
    if !input
        .text
        .bytes()
        .all(|c| c.is_ascii_alphanumeric() || c.is_ascii_whitespace() || c == b'-')
    {
        return Err("expected ASCII words");
    }
    let lower = input.text.to_ascii_lowercase();
    let mut slug = lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty() && !input.stopwords.iter().any(|w| w.eq_ignore_ascii_case(s)))
        .collect::<Vec<_>>()
        .join("-");
    if input.max_length > 0 {
        slug.truncate(input.max_length);
        slug.truncate(slug.trim_end_matches('-').len());
    }
    Ok(slug)
}
