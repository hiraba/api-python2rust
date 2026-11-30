//! Clip formatting ranges to source lines.
//!
//! ```rust
//! use black_line_ranges::{sanitize, Input};
//! let input: Input = serde_json::from_str(r#"{"source":"a\nb\nc\n","ranges":[[0,2],[3,10],[7,8]]}"#)?;
//! let result = sanitize(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[[1,2],[3,3]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub source: String,
    pub ranges: Vec<(i64, i64)>,
}

/// Uses one-based inclusive input ranges. Wholly out-of-bounds or inverted ranges are dropped; input order is preserved.
pub fn sanitize(input: &Input) -> Result<Vec<(i64, i64)>, &'static str> {
    let count = input.source.bytes().filter(|&b| b == b'\n').count() as i64
        + i64::from(!input.source.is_empty() && !input.source.ends_with('\n'));
    Ok(input
        .ranges
        .iter()
        .filter_map(|&(s, e)| {
            let lo = s.max(1);
            let hi = e.min(count);
            (lo <= hi).then_some((lo, hi))
        })
        .collect())
}
