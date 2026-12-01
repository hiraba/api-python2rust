//! Format an Excel A1 cell address.
//!
//! ```rust
//! use xlwt_cell_address::{cell_address, Input};
//! let input: Input = serde_json::from_str(r##"{"row":18,"column":27,"row_abs":true,"col_abs":false}"##)?;
//! let result = cell_address(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""AB$19""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub row: u32,
    pub column: u32,
    pub row_abs: bool,
    pub col_abs: bool,
}

/// Formats zero-based BIFF8 coordinates with optional absolute row and column markers.
pub fn cell_address(input: &Input) -> Result<String, &'static str> {
    if input.row >= 65536 || input.column >= 256 {
        return Err("coordinates exceed BIFF8 limits");
    }
    let mut n = input.column + 1;
    let mut col = String::new();
    while n > 0 {
        n -= 1;
        col.insert(0, (b'A' + (n % 26) as u8) as char);
        n /= 26;
    }
    let marker = |absolute| if absolute { "$" } else { "" };
    Ok(format!(
        "{}{}{}{}",
        marker(input.col_abs),
        col,
        marker(input.row_abs),
        input.row + 1
    ))
}
