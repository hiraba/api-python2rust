//! Map character offsets to source positions.
//!
//! ```rust
//! use asttokens_source_positions::{source_positions, Input};
//! let input: Input = serde_json::from_str(r##"{"source":"雪\r\nabc\n","offsets":[0,1,2,3,7,20]}"##)?;
//! let result = source_positions(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[[1,0],[1,1],[1,2],[2,0],[3,0],[3,0]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub source: String,
    pub offsets: Vec<i64>,
}

/// Counts Unicode code points and recognizes CR, LF and CRLF. Out-of-range offsets are clamped.
pub fn source_positions(input: &Input) -> Result<Vec<(usize, usize)>, &'static str> {
    let mut starts = vec![0];
    let mut chars = input.source.chars().peekable();
    let mut len = 0;
    while let Some(c) = chars.next() {
        len += 1;
        if c == '\r' && chars.peek() == Some(&'\n') {
            chars.next();
            len += 1;
        }
        if matches!(c, '\r' | '\n') {
            starts.push(len);
        }
    }
    Ok(input
        .offsets
        .iter()
        .map(|&offset| {
            let i = offset.clamp(0, len as i64) as usize;
            let row = starts.partition_point(|&s| s <= i);
            (row, i - starts[row - 1])
        })
        .collect())
}
