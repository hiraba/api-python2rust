//! Decode WebSocket closing status and reason.
//!
//! ```rust
//! use websockets_close::{close_reason, Input};
//! let input: Input = serde_json::from_str(r#"{"payload":[3,232,98,121,101]}"#)?;
//! let result = close_reason(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[1000,"bye"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub payload: Vec<u8>,
}

/// Accepts a close payload of at most 125 bytes. Checks external status codes and validates UTF-8 reason text. An empty payload returns 1005 and an empty reason.
pub fn close_reason(input: &Input) -> Result<(u16, String), &'static str> {
    if input.payload.is_empty() {
        return Ok((1005, String::new()));
    }
    if !(2..=125).contains(&input.payload.len()) {
        return Err("Invalid close payload length");
    }
    let code = u16::from_be_bytes([input.payload[0], input.payload[1]]);
    if !matches!(code,1000..=1003|1007..=1014|3000..=4999) {
        return Err("Invalid close code");
    }
    let reason = std::str::from_utf8(&input.payload[2..]).map_err(|_| "Invalid UTF-8 reason")?;
    Ok((code, reason.into()))
}
