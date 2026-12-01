//! Build a hierarchical S2 cell token.
//!
//! ```rust
//! use s2sphere_cell_token::{cell_token, Input};
//! let input: Input = serde_json::from_str(r##"{"face":2,"position":"123456789","level":17}"##)?;
//! let result = cell_token(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""4000000004""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub face: u8,
    pub position: String,
    pub level: u8,
}

/// Uses a cube face, 61-bit Hilbert position supplied as a decimal string, and a level from 0 to 30.
pub fn cell_token(input: &Input) -> Result<String, &'static str> {
    let p = input
        .position
        .parse::<u64>()
        .map_err(|_| "invalid position")?;
    if input.face > 5 || input.level > 30 || p >= 1u64 << 61 {
        return Err("invalid S2 coordinates");
    }
    let bit = 1u64 << (2 * (30 - input.level));
    let id = (((input.face as u64) << 61) | p | 1) & !(bit - 1);
    let token = format!("{:016x}", id | bit);
    Ok(token.trim_end_matches('0').to_owned())
}
