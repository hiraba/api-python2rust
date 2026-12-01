//! Find hyphenation positions using supplied patterns.
//!
//! ```rust
//! use pyphen_pattern_hyphens::{pattern_hyphens, Input};
//! let input: Input = serde_json::from_str(r##"{"word":"banana","patterns":["ba1na","na1na"],"left":1,"right":1}"##)?;
//! let result = pattern_hyphens(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[2,4]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub word: String,
    pub patterns: Vec<String>,
    pub left: usize,
    pub right: usize,
}

/// Supports standard digit-weighted, lowercase ASCII Liang patterns and configurable left/right margins. No dictionary download is needed.
pub fn pattern_hyphens(input: &Input) -> Result<Vec<usize>, &'static str> {
    if !input.word.bytes().all(|b| b.is_ascii_alphabetic())
        || input.word.len() > 2048
        || input.patterns.len() > 2048
    {
        return Err("invalid word or pattern count");
    }
    let word = format!(".{}.", input.word.to_ascii_lowercase());
    let mut scores = vec![0u8; word.len() + 1];
    let mut patterns = std::collections::BTreeMap::new();
    for pat in &input.patterns {
        let mut letters = String::new();
        let mut weights = vec![0];
        let mut digit = false;
        for c in pat.bytes() {
            if c.is_ascii_digit() && !digit {
                *weights.last_mut().unwrap() = c - b'0';
                digit = true;
            } else if c == b'.' || c.is_ascii_lowercase() {
                letters.push(c as char);
                weights.push(0);
                digit = false;
            } else {
                return Err("invalid pattern");
            }
        }
        if letters.is_empty() || letters.len() > 64 {
            return Err("expected 1 to 64 pattern letters");
        }
        if weights.iter().any(|&score| score != 0) {
            patterns.insert(letters, weights);
        }
    }
    if patterns.is_empty() {
        return Err("expected at least one weighted pattern");
    }
    for (letters, weights) in patterns {
        for i in 0..word.len() - 1 {
            if word[i..].starts_with(&letters) {
                for (j, &w) in weights.iter().enumerate() {
                    scores[i + j] = scores[i + j].max(w);
                }
            }
        }
    }
    let n = input.word.len();
    Ok((0..=n)
        .filter(|&i| i >= input.left && n - i >= input.right && scores[i + 1] % 2 == 1)
        .collect())
}
