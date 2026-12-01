//! Locate a text cursor by Unicode character offset.
//!
//! ```rust
//! use prompt_toolkit_position::{cursor_position, Input};
//! let input: Input = serde_json::from_str(r##"{"text":"π\n日本","index":3}"##)?;
//! let result = cursor_position(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[1,1]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
    pub index: usize,
}

/// Returns zero-based row and column for offsets through end of text. A newline advances the row and a tab counts as one character.
pub fn cursor_position(input: &Input) -> Result<(usize, usize), &'static str> {
    let mut row = 0;
    let mut col = 0;
    let mut chars = input.text.chars();
    for _ in 0..input.index {
        match chars.next() {
            Some('\n') => {
                row += 1;
                col = 0;
            }
            Some(_) => col += 1,
            None => return Err("offset beyond end of text"),
        }
    }
    Ok((row, col))
}
