//! Encode a WebSocket server binary frame.
//!
//! ```rust
//! use wsproto_server_frame::{server_frame, Input};
//! let input: Input = serde_json::from_str(r##"{"data":[0,42,255]}"##)?;
//! let result = server_frame(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[130,3,0,42,255]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub data: Vec<u8>,
}

/// Writes a final, unmasked binary message with short, 16-bit or 64-bit payload length.
pub fn server_frame(input: &Input) -> Result<Vec<u8>, &'static str> {
    let n = input.data.len();
    let mut frame = vec![0x82];
    match n {
        0..=125 => frame.push(n as u8),
        126..=65535 => {
            frame.push(126);
            frame.extend((n as u16).to_be_bytes());
        }
        _ => {
            frame.push(127);
            frame.extend((n as u64).to_be_bytes());
        }
    }
    frame.extend(&input.data);
    Ok(frame)
}
