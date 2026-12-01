//! Compute a wheel RECORD digest and byte length.
//!
//! ```rust
//! use wheel_record_hash::{record_hash, Input};
//! let input: Input = serde_json::from_str(r##"{"text":"Hello, wheel!\n"}"##)?;
//! let result = record_hash(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["sha256=jvTzTA_-He87wtqrO6v0tx1oPbzeciknG8JGM_vZp9M",14]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
}

/// Hashes one UTF-8 file using the SHA-256 and unpadded URL-safe Base64 encoding used in wheel RECORD entries.
pub fn record_hash(input: &Input) -> Result<(String, usize), &'static str> {
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    use sha2::{Digest, Sha256};
    let digest = URL_SAFE_NO_PAD.encode(Sha256::digest(input.text.as_bytes()));
    Ok((format!("sha256={digest}"), input.text.len()))
}
