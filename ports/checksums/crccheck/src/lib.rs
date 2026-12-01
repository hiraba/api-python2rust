//! Compute CRC-16 and CRC-32 checksums.
//!
//! ```rust
//! use crccheck_checksum::{checksum, Input};
//! let input: Input = serde_json::from_str(r##"{"algorithm":"crc32","data":[49,50,51,52,53,54,55,56,57]}"##)?;
//! let result = checksum(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"3421780262"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub algorithm: String,
    pub data: Vec<u8>,
}

/// Selects MODBUS, XMODEM or CRC-32/ISO-HDLC for binary input.
pub fn checksum(input: &Input) -> Result<u32, &'static str> {
    let (mut crc, poly, reverse, xor) = match input.algorithm.as_str() {
        "modbus" => (0xffffu32, 0xa001, true, 0),
        "xmodem" => (0, 0x1021, false, 0),
        "crc32" => (u32::MAX, 0xedb88320, true, u32::MAX),
        _ => return Err("unknown algorithm"),
    };
    for &byte in &input.data {
        if reverse {
            crc ^= byte as u32;
            for _ in 0..8 {
                crc = if crc & 1 == 1 {
                    (crc >> 1) ^ poly
                } else {
                    crc >> 1
                };
            }
        } else {
            crc ^= (byte as u32) << 8;
            for _ in 0..8 {
                crc = ((crc << 1) ^ if crc & 0x8000 != 0 { poly } else { 0 }) & 0xffff;
            }
        }
    }
    Ok(crc ^ xor)
}
