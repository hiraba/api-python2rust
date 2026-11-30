//! Encode zero-based positions as Excel A1 references.
//!
//! ```rust
//! use xlsxwriter_cell::{cell, Input};
//! let input: Input = serde_json::from_str(r#"{"row":4,"column":27,"absolute_row":true,"absolute_column":true}"#)?;
//! let result = cell(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#""$AB$5""#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub row: u32,
    pub column: u32,
    pub absolute_row: bool,
    pub absolute_column: bool,
}

/// Supports the Excel worksheet grid and independent absolute row and column markers.
pub fn cell(input: &Input) -> Result<String, &'static str> {
    if input.row >= 1048576 || input.column >= 16384 {
        return Err("Position outside Excel worksheet");
    }
    let mut number = input.column + 1;
    let mut letters = Vec::new();
    while number > 0 {
        number -= 1;
        letters.push(char::from(b'A' + (number % 26) as u8));
        number /= 26;
    }
    let column: String = letters.into_iter().rev().collect();
    let col_mark = if input.absolute_column { "$" } else { "" };
    let row_mark = if input.absolute_row { "$" } else { "" };
    Ok(format!("{col_mark}{column}{row_mark}{}", input.row + 1))
}
