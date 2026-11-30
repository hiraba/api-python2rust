//! Route Redis Cluster keys to hash slots.
//!
//! ```rust
//! use redis_keyslot::{key_slot, Input};
//! let input: Input = serde_json::from_str(r#"{"key":"orders:{tokyo}:42"}"#)?;
//! let result = key_slot(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#"7598"#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub key: String,
}

/// Accepts UTF-8 keys, including hash tags in braces. Returns an integer from 0 to 16383.
pub fn key_slot(input: &Input) -> Result<u16, &'static str> {
    let mut bytes = input.key.as_bytes();
    if let Some(open) = bytes.iter().position(|&b| b == b'{') {
        let tail = &bytes[open + 1..];
        if let Some(close) = tail.iter().position(|&b| b == b'}').filter(|&n| n > 0) {
            bytes = &tail[..close];
        }
    }
    let mut crc = 0u16;
    for &byte in bytes {
        crc ^= u16::from(byte) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 {
                (crc << 1) ^ 0x1021
            } else {
                crc << 1
            };
        }
    }
    Ok(crc % 16384)
}
