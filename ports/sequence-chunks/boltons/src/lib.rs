//! Partition JSON arrays into successive chunks.
//!
//! ```rust
//! use boltons_chunked::{chunked, Input};
//! let input: Input = serde_json::from_str(r#"{"items":["a","b","c","d","e"],"size":2}"#)?;
//! let result = chunked(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#"[["a","b"],["c","d"],["e"]]"#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub items: Vec<serde_json::Value>,
    pub size: usize,
}

/// Accepts a positive chunk size. The final chunk keeps its actual length.
pub fn chunked(input: &Input) -> Result<Vec<Vec<serde_json::Value>>, &'static str> {
    if input.size == 0 {
        return Err("Chunk size must be positive");
    }
    Ok(input
        .items
        .chunks(input.size)
        .map(|chunk| chunk.to_vec())
        .collect())
}
