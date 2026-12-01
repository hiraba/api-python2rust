//! Encode UUIDs in shortuuid's default alphabet.
//!
//! ```rust
//! use shortuuid_compact_uuid::{compact_uuid, Input};
//! let input: Input = serde_json::from_str(r##"{"uuid":"00112233-4455-6677-8899-aabbccddeeff"}"##)?;
//! let result = compact_uuid(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""22ghH4zaK3XvUrCp48wnCb""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub uuid: String,
}

/// Converts a canonical hyphenated UUID into a left-padded 22-character base-57 string.
pub fn compact_uuid(input: &Input) -> Result<String, &'static str> {
    let s = &input.uuid;
    if s.len() != 36
        || !s.bytes().enumerate().all(|(i, c)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                c == b'-'
            } else {
                c.is_ascii_hexdigit()
            }
        })
    {
        return Err("expected canonical UUID");
    }
    let mut n = u128::from_str_radix(&s.replace('-', ""), 16).unwrap();
    let alphabet = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
    let mut chars = [alphabet[0]; 22];
    for c in chars.iter_mut().rev() {
        *c = alphabet[(n % 57) as usize];
        n /= 57;
    }
    Ok(String::from_utf8(chars.to_vec()).unwrap())
}
