//! Split text into grapheme clusters.
//!
//! ```rust
//! use uniseg_graphemes::{graphemes, Input};
//! let input: Input = serde_json::from_str(r##"{"text":"é🇯🇵👩‍💻茶"}"##)?;
//! let result = graphemes(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["é","🇯🇵","👩‍💻","茶"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
}

/// Uses Unicode 16 extended grapheme boundaries, including combining marks, flags and emoji ZWJ sequences.
pub fn graphemes(input: &Input) -> Result<Vec<String>, &'static str> {
    use unicode_segmentation::UnicodeSegmentation;
    Ok(input.text.graphemes(true).map(str::to_owned).collect())
}
