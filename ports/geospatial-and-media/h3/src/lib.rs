//! Find the parent of an H3 cell.
//!
//! ```rust
//! use h3_cell_parent::{cell_parent, Input};
//! let input: Input = serde_json::from_str(r##"{"cell":"8928308280fffff","resolution":5}"##)?;
//! let result = cell_parent(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""85283083fffffff""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub cell: String,
    pub resolution: u8,
}

/// Validates a hexadecimal cell index and returns its ancestor at any resolution up to the current one.
pub fn cell_parent(input: &Input) -> Result<String, &'static str> {
    let n = u64::from_str_radix(&input.cell, 16).map_err(|_| "invalid H3 index")?;
    let res = ((n >> 52) & 15) as u8;
    let base = (n >> 45) & 127;
    if n >> 59 != 1 || (n >> 56) & 7 != 0 || base > 121 || input.resolution > res {
        return Err("invalid cell or parent resolution");
    }
    let pentagon = [4, 14, 24, 38, 49, 58, 63, 72, 83, 97, 107, 117].contains(&base);
    let mut leading = true;
    for level in 1..=15 {
        let digit = (n >> (3 * (15 - level))) & 7;
        if level <= res {
            if digit == 7 || pentagon && leading && digit == 1 {
                return Err("invalid H3 digit");
            }
            leading &= digit == 0;
        } else if digit != 7 {
            return Err("invalid trailing digit");
        }
    }
    let mask = (1u64 << (3 * (15 - input.resolution))) - 1;
    Ok(format!(
        "{:x}",
        (n & !(15u64 << 52)) | ((input.resolution as u64) << 52) | mask
    ))
}
