//! Apply WebSocket payload masking.
//!
//! ```rust
//! use websocket_client_apply_mask::{apply_mask, Input};
//! let input: Input = serde_json::from_str(r##"{"key":[1,2,3,4],"data":[65,66,67,68,69]}"##)?;
//! let result = apply_mask(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[64,64,64,64,68]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub key: Vec<u8>,
    pub data: Vec<u8>,
}

/// Applies a four-byte XOR mask to arbitrary frame data.
pub fn apply_mask(input: &Input) -> Result<Vec<u8>, &'static str> {
    if input.key.len() != 4 {
        return Err("expected four mask bytes");
    }
    Ok(input
        .data
        .iter()
        .enumerate()
        .map(|(i, v)| v ^ input.key[i % 4])
        .collect())
}
