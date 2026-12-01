//! Encode HPACK prefix integers.
//!
//! ```rust
//! use hpack_integer::{encode_integer, Input};
//! let input: Input = serde_json::from_str(r##"{"value":1337,"bits":5}"##)?;
//! let result = encode_integer(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[31,154,10]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub value: u64,
    pub bits: u8,
}

/// Encodes unsigned 64-bit values with a prefix width from one to eight bits and returns the wire bytes.
pub fn encode_integer(input: &Input) -> Result<Vec<u8>, &'static str> {
    if !(1..=8).contains(&input.bits) {
        return Err("prefix width must be 1 through 8");
    }
    let max = (1u64 << input.bits) - 1;
    if input.value < max {
        return Ok(vec![input.value as u8]);
    }
    let mut remaining = input.value - max;
    let mut bytes = vec![max as u8];
    while remaining >= 128 {
        bytes.push((remaining as u8 & 127) | 128);
        remaining >>= 7;
    }
    bytes.push(remaining as u8);
    Ok(bytes)
}
