//! Decode DOS archive timestamps.
//!
//! ```rust
//! use rarfile_dos_timestamp::{dos_timestamp, Input};
//! let input: Input = serde_json::from_str(r##"{"stamp":1487424047}"##)?;
//! let result = dos_timestamp(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[2024,5,8,9,17,30]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub stamp: u32,
}

/// Extracts six packed fields from an unsigned 32-bit word, preserving even out-of-calendar field values just as the reference decoder does.
pub fn dos_timestamp(input: &Input) -> Result<[u32; 6], &'static str> {
    let v = input.stamp;
    Ok([
        1980 + (v >> 25),
        v >> 21 & 15,
        v >> 16 & 31,
        v >> 11 & 31,
        v >> 5 & 63,
        (v & 31) * 2,
    ])
}
