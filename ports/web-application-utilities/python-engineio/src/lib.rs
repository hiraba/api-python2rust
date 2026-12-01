//! Encode a binary Engine.IO message.
//!
//! ```rust
//! use python_engineio_binary_packet::{binary_packet, Input};
//! let input: Input = serde_json::from_str(r##"{"data":[0,255,128,10]}"##)?;
//! let result = binary_packet(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""bAP+ACg==""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub data: Vec<u8>,
}

/// Produces the base64 transport form with its b prefix for arbitrary message bytes.
pub fn binary_packet(input: &Input) -> Result<String, &'static str> {
    use base64::Engine;
    Ok(format!(
        "b{}",
        base64::engine::general_purpose::STANDARD.encode(&input.data)
    ))
}
