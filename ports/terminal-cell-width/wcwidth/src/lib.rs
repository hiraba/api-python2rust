//! Measure terminal cell widths per Unicode scalar.
//!
//! ```rust
//! use wcwidth_codepoints::{cell_widths, Input};
//! let input: Input = serde_json::from_str(r##"{"text":"a界🙂"}"##)?;
//! let result = cell_widths(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[1,2,2]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

mod width_table;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
}

/// Measures individual code points using the pinned release’s default width table, including control values of −1. The result has one value per scalar.
pub fn cell_widths(input: &Input) -> Result<Vec<i8>, &'static str> {
    Ok(input
        .text
        .chars()
        .map(|c| {
            let point = u32::from(c);
            let index = width_table::RANGES.partition_point(|&(end, _)| end < point);
            width_table::RANGES[index].1
        })
        .collect())
}
