//! Encode bytes as unpadded URL-safe Base64.
//!
//! ```rust
//! use itsdangerous_base64::{base64_encode, Input};
//! let input: Input = serde_json::from_str(r#"{"data":[251,255,0,1]}"#)?;
//! let result = base64_encode(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#""-_8AAQ""#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub data: Vec<u8>,
}

/// Returns just the encoded ASCII text for a byte array. Signing and verification belong to separate upstream APIs.
pub fn base64_encode(input: &Input) -> Result<String, &'static str> {
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    Ok(URL_SAFE_NO_PAD.encode(&input.data))
}
