//! Extract Markdown ATX heading levels.
//!
//! ```rust
//! use mistletoe_heading_levels::{heading_levels, Input};
//! let input: Input = serde_json::from_str(r##"{"source":"# Start\n\n  ### Three ###"}"##)?;
//! let result = heading_levels(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[1,3]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub source: String,
}

/// Accepts single-line plain headings and blank lines with up to three leading spaces and optional closing hashes.
pub fn heading_levels(input: &Input) -> Result<Vec<usize>, &'static str> {
    let mut result = Vec::new();
    for line in input.source.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let trimmed = line.trim_start_matches(' ');
        let level = trimmed.bytes().take_while(|&b| b == b'#').count();
        if line.len() - trimmed.len() > 3
            || !(1..=6).contains(&level)
            || !trimmed[level..].starts_with([' ', '\t']) && !trimmed[level..].is_empty()
        {
            return Err("expected ATX headings");
        }
        result.push(level);
    }
    Ok(result)
}
