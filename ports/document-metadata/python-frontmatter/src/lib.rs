//! Read JSON front matter and document text.
//!
//! ```rust
//! use frontmatter_json::{parse_document, Input};
//! let input: Input = serde_json::from_str(r##"{"text":"{\n\"title\":\"Rust\"\n}\n\nHello"}"##)?;
//! let result = parse_document(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[{"title":"Rust"},"Hello"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
}

/// Accepts an opening and closing brace each on its own line. Plain text has empty metadata. Strips surrounding document whitespace.
pub fn parse_document(
    input: &Input,
) -> Result<(serde_json::Map<String, serde_json::Value>, String), &'static str> {
    let normalized = input.text.replace("\r\n", "\n");
    let text = normalized.trim();
    let mut offset = 0;
    let mut boundaries = text.split_inclusive('\n').filter_map(|line| {
        let start = offset;
        offset += line.len();
        matches!(line.trim_end_matches('\n'), "{" | "}").then_some(start)
    });
    let (Some(first), Some(last)) = (boundaries.next(), boundaries.next()) else {
        return Ok((Default::default(), text.to_owned()));
    };
    let object = format!("{{{}}}", &text[first + 1..last]);
    let metadata = serde_json::from_str(&object).map_err(|_| "invalid JSON front matter")?;
    Ok((metadata, text[last + 1..].trim().to_owned()))
}
