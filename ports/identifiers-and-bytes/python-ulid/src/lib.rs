//! Encode 128-bit ULIDs.
//!
//! ```rust
//! use python_ulid_encode_bytes::{encode_bytes, Input};
//! let input: Input = serde_json::from_str(r##"{"data":[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15]}"##)?;
//! let result = encode_bytes(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""00041061050R3GG28A1C60T3GF""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub data: Vec<u8>,
}

/// Encodes exactly 16 big-endian bytes using the 26-character Crockford representation.
pub fn encode_bytes(input: &Input) -> Result<String, &'static str> {
    let b: [u8; 16] = input
        .data
        .as_slice()
        .try_into()
        .map_err(|_| "expected 16 bytes")?;
    let mut n = u128::from_be_bytes(b);
    let mut chars = [b'0'; 26];
    for c in chars.iter_mut().rev() {
        *c = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ"[(n & 31) as usize];
        n >>= 5;
    }
    Ok(String::from_utf8(chars.to_vec()).unwrap())
}
