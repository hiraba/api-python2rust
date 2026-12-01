//! Align text columns.
//!
//! ```rust
//! use texttable_aligned_rows::{aligned_rows, Input};
//! let input: Input = serde_json::from_str(r##"{"rows":[["tea","1"],["coffee","12"]]}"##)?;
//! let result = aligned_rows(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""tea      1 \ncoffee   12""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub rows: Vec<Vec<String>>,
}

/// Renders left-aligned rectangular ASCII tables without borders or headers, using text columns and unlimited width.
pub fn aligned_rows(input: &Input) -> Result<String, &'static str> {
    let n = input.rows.first().map_or(0, Vec::len);
    if n == 0 {
        return Err("expected at least one cell");
    }
    let mut widths = vec![0; n];
    for row in &input.rows {
        if row.len() != n {
            return Err("ragged rows");
        }
        for (i, s) in row.iter().enumerate() {
            if !s.bytes().all(|c| (32..127).contains(&c)) {
                return Err("expected printable ASCII");
            }
            widths[i] = widths[i].max(s.len());
        }
    }
    Ok(input
        .rows
        .iter()
        .map(|row| {
            row.iter()
                .zip(&widths)
                .map(|(s, &w)| format!("{s:<w$}"))
                .collect::<Vec<_>>()
                .join("   ")
        })
        .collect::<Vec<_>>()
        .join("\n"))
}
