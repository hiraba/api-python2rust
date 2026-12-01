//! Resolve a single HTTP byte range.
//!
//! ```rust
//! use webob_content_range::{content_range, Input};
//! let input: Input = serde_json::from_str(r##"{"range":"bytes=3-8","length":6}"##)?;
//! let result = content_range(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""bytes 3-5/6""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub range: String,
    pub length: u64,
}

/// Supports closed, open-ended and positive suffix byte ranges with a positive resource length. An unsatisfiable range returns null.
pub fn content_range(input: &Input) -> Result<Option<String>, &'static str> {
    if input.length == 0 {
        return Err("expected positive length");
    }
    let (a, b) = input
        .range
        .strip_prefix("bytes=")
        .and_then(|v| v.split_once('-'))
        .ok_or("expected bytes range")?;
    let num = |s: &str| s.parse::<u64>().map_err(|_| "invalid position");
    let (start, end) = if a.is_empty() {
        let count = num(b)?;
        if count == 0 {
            return Err("suffix must be positive");
        }
        if count > input.length {
            return Ok(None);
        }
        (input.length - count, input.length - 1)
    } else {
        let start = num(a)?;
        let end = if b.is_empty() {
            input.length - 1
        } else {
            num(b)?.min(input.length - 1)
        };
        (start, end)
    };
    Ok((start <= end).then(|| format!("bytes {start}-{end}/{}", input.length)))
}
