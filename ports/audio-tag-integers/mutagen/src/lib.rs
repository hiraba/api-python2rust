//! Encode ID3 syncsafe size integers.
//!
//! ```rust
//! use mutagen_syncsafe::{encode, Input};
//! let input: Input = serde_json::from_str(r#"{"value":504,"width":4,"big_endian":true}"#)?;
//! let result = encode(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[0,0,3,120]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub value: u64,
    pub width: usize,
    pub big_endian: bool,
}

/// Encodes unsigned values in one to eight 7-bit bytes using either byte order. Values that do not fit the specified width are rejected.
pub fn encode(input: &Input) -> Result<Vec<u8>, &'static str> {
    if !(1..=8).contains(&input.width) {
        return Err("Expected one to eight bytes");
    }
    let mut value = input.value;
    let mut bytes = Vec::with_capacity(input.width);
    for _ in 0..input.width {
        bytes.push((value & 127) as u8);
        value >>= 7;
    }
    if value != 0 {
        return Err("Value exceeds width");
    }
    if input.big_endian {
        bytes.reverse();
    }
    Ok(bytes)
}
