//! Parse A1 coordinates, absolute references, and whole row or column ranges.
//!
//! ```rust
//! use openpyxl_ranges::{range_boundaries, Input};
//! let input: Input = serde_json::from_str(r###"{"range":"$B$2:D10"}"###)?;
//! let result = range_boundaries(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use regex::Regex;
use serde::Deserialize;
use std::sync::LazyLock;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub range: String,
}
fn cell(s: &str) -> Result<(Option<u32>, Option<u32>), &'static str> {
    static CELL: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^\$?([a-zA-Z]{1,3})?\$?([0-9]+)?$").unwrap());
    let c = CELL.captures(s).ok_or("Invalid A1 coordinate")?;
    let column = c.get(1).map(|m| {
        m.as_str().bytes().fold(0u32, |n, b| {
            n * 26 + u32::from(b.to_ascii_uppercase() - b'A' + 1)
        })
    });
    let row = c
        .get(2)
        .map(|m| m.as_str().parse::<u32>())
        .transpose()
        .map_err(|_| "Row exceeds u32")?;
    if column.is_none() && row.is_none() {
        return Err("Expected a row or column");
    }
    Ok((column, row))
}
pub fn range_boundaries(i: &Input) -> Result<[Option<u32>; 4], &'static str> {
    let (first, last) = i.range.split_once(':').unwrap_or((&i.range, &i.range));
    let (a, b) = cell(first)?;
    let (c, d) = cell(last)?;
    if a.is_some() != c.is_some() || b.is_some() != d.is_some() {
        return Err("Range endpoints have different coordinate types");
    }
    Ok([a, b, c, d])
}
