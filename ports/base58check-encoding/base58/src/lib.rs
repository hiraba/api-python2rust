//! Encode byte payloads with Base58Check.
//!
//! ```rust
//! use base58_check::{encode_check, Input};
//! let input: Input = serde_json::from_str(r##"{"payload":[0,1,2,3,255]}"##)?;
//! let result = encode_check(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""1An6y3NqJeh""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub payload: Vec<u8>,
}

/// Appends the four-byte double-SHA-256 checksum and uses the Bitcoin Base58 alphabet. Supports up to 4096 payload bytes.
pub fn encode_check(input: &Input) -> Result<String, &'static str> {
    use sha2::{Digest, Sha256};
    const ALPHABET: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
    if input.payload.len() > 4096 {
        return Err("maximum payload is 4096 bytes");
    }
    let digest = Sha256::digest(Sha256::digest(&input.payload));
    let data = input.payload.iter().chain(&digest[..4]);
    let zeroes = data.clone().take_while(|&&b| b == 0).count();
    let mut digits: Vec<u8> = Vec::new();
    for &byte in data {
        let mut carry = u32::from(byte);
        for d in &mut digits {
            carry += u32::from(*d) * 256;
            *d = (carry % 58) as u8;
            carry /= 58;
        }
        while carry > 0 {
            digits.push((carry % 58) as u8);
            carry /= 58;
        }
    }
    let mut result = "1".repeat(zeroes);
    result.extend(
        digits
            .iter()
            .rev()
            .map(|&i| char::from(ALPHABET[i as usize])),
    );
    Ok(result)
}
