//! Wrap prose to a column width.
//!
//! ```rust
//! use textwrap3_wrap_words::{wrap_words, Input};
//! let input: Input = serde_json::from_str(r##"{"text":"one two three","width":7}"##)?;
//! let result = wrap_words(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["one two","three"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
    pub width: usize,
}

/// Wraps single-space-separated ASCII words and breaks long words. Hyphenated words and other whitespace are outside this API.
pub fn wrap_words(input: &Input) -> Result<Vec<String>, &'static str> {
    if input.width == 0
        || !input
            .text
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b' ')
        || input.text.split(' ').any(|w| w.is_empty()) && !input.text.is_empty()
    {
        return Err("expected words, single spaces and positive width");
    }
    let mut lines = Vec::new();
    let mut line = String::new();
    for mut word in input.text.split_whitespace() {
        if !line.is_empty() {
            if word.len() <= input.width
                && word.len() > input.width - line.len() - usize::from(line.len() < input.width)
            {
                lines.push(std::mem::take(&mut line));
            } else if line.len() < input.width {
                line.push(' ');
            } else {
                lines.push(std::mem::take(&mut line));
            }
        }
        while word.len() > input.width - line.len() {
            let n = input.width - line.len();
            line.push_str(&word[..n]);
            word = &word[n..];
            lines.push(std::mem::take(&mut line));
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    Ok(lines)
}
