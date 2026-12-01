//! Tokenize search text into character n-grams.
//!
//! ```rust
//! use whoosh_ngrams::{ngrams, Input};
//! let input: Input = serde_json::from_str(r##"{"text":"日本語","min":1,"max":2}"##)?;
//! let result = ngrams(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["日","日本","本","本語","語"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
    pub min: usize,
    pub max: usize,
}

/// Returns indexing-mode tokens including spaces and punctuation. Supports lengths 1–32 and at most 8192 input characters.
pub fn ngrams(input: &Input) -> Result<Vec<String>, &'static str> {
    if input.min == 0
        || input.max < input.min
        || input.max > 32
        || input.text.chars().count() > 8192
    {
        return Err("expected 1 <= min <= max <= 32 and at most 8192 characters");
    }
    let chars: Vec<_> = input.text.chars().collect();
    let mut tokens = Vec::new();
    for start in 0..chars.len() {
        for size in input.min..=input.max.min(chars.len() - start) {
            tokens.push(chars[start..start + size].iter().collect());
        }
    }
    Ok(tokens)
}
