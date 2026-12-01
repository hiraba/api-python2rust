//! Look up an emoji's English shortcode.
//!
//! ```rust
//! use emoji_english_name::{english_name, Input};
//! let input: Input = serde_json::from_str(r##"{"text":"👩‍🚀"}"##)?;
//! let result = english_name(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"":woman_astronaut:""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

include!("names.rs");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
}

/// Looks up a single complete emoji sequence in the pinned English emoji database and returns null for other strings.
pub fn english_name(input: &Input) -> Result<Option<&'static str>, &'static str> {
    Ok(NAMES
        .binary_search_by_key(&input.text.as_str(), |&(k, _)| k)
        .ok()
        .map(|i| NAMES[i].1))
}
