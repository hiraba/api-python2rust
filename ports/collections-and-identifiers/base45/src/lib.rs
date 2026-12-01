//! Encode bytes in Base45.
//!
//! ```rust
//! use base45_encode::{encode, Input};
//! let input: Input = serde_json::from_str(r##"{"data":[65,66,67]}"##)?;
//! let result = encode(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""BB8M1""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub data: Vec<u8>,
}

/// Encodes two-byte groups and a possible trailing byte using the RFC 9285 alphabet.
pub fn encode(input: &Input) -> Result<String, &'static str> {
    let chars = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";
    let mut out = String::new();
    for pair in input.data.chunks(2) {
        let n = if pair.len() == 2 {
            usize::from(pair[0]) * 256 + usize::from(pair[1])
        } else {
            usize::from(pair[0])
        };
        out.push(chars[n % 45] as char);
        out.push(chars[n / 45 % 45] as char);
        if pair.len() == 2 {
            out.push(chars[n / 2025] as char);
        }
    }
    Ok(out)
}
