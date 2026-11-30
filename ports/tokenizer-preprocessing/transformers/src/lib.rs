//! Map raw bytes into the GPT-2 tokenizer alphabet.
//!
//! ```rust
//! use transformers_byte_alphabet::{encode_bytes, Input};
//! let input: Input = serde_json::from_str(r#"{"data":[32,72,105,10,255]}"#)?;
//! let result = encode_bytes(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""ĠHiĊÿ""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub data: Vec<u8>,
}

/// Converts arbitrary byte arrays into the reversible pre-BPE Unicode representation. It consumes no model files.
pub fn encode_bytes(input: &Input) -> Result<String, &'static str> {
    let mut alphabet = ['\0'; 256];
    let mut replacement = 256;
    for byte in 0..=u8::MAX {
        let code = if matches!(byte,33..=126 | 161..=172 | 174..=255) {
            u32::from(byte)
        } else {
            replacement += 1;
            replacement - 1
        };
        alphabet[usize::from(byte)] = char::from_u32(code).unwrap();
    }
    Ok(input
        .data
        .iter()
        .map(|b| alphabet[usize::from(*b)])
        .collect())
}
