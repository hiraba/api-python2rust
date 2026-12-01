//! Decode a MongoDB ObjectId.
//!
//! ```rust
//! use pymongo_objectid::{decode_id, Input};
//! let input: Input = serde_json::from_str(r##"{"hex":"507f1f77bcf86cd799439011"}"##)?;
//! let result = decode_id(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[1350508407,[80,127,31,119,188,248,108,215,153,67,144,17]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub hex: String,
}

/// Decodes all 12 bytes of a hexadecimal ObjectId and returns its unsigned creation timestamp in Unix seconds.
pub fn decode_id(input: &Input) -> Result<(u32, [u8; 12]), &'static str> {
    let text = &input.hex;
    if text.len() != 24 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("expected 24 hexadecimal digits");
    }
    let mut bytes = [0; 12];
    for (index, byte) in bytes.iter_mut().enumerate() {
        *byte =
            u8::from_str_radix(&text[index * 2..index * 2 + 2], 16).map_err(|_| "invalid byte")?;
    }
    Ok((
        u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
        bytes,
    ))
}
