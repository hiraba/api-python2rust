//! Serialize HTTP/2 SETTINGS frames.
//!
//! ```rust
//! use hyperframe_settings::{settings_frame, Input};
//! let input: Input = serde_json::from_str(r##"{"settings":[[1,4096],[3,100]],"ack":false}"##)?;
//! let result = settings_frame(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[0,0,12,4,0,0,0,0,0,0,1,0,0,16,0,0,3,0,0,0,100]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub settings: Vec<(u8, u32)>,
    pub ack: bool,
}

/// Encodes ordered unique 8-bit setting IDs and unsigned 32-bit values on stream zero. ACK frames must be empty.
pub fn settings_frame(input: &Input) -> Result<Vec<u8>, &'static str> {
    if input.ack && !input.settings.is_empty() {
        return Err("ACK must have no settings");
    }
    let mut seen = [false; 256];
    let mut bytes = vec![0, 0, 0, 4, u8::from(input.ack), 0, 0, 0, 0];
    for &(id, value) in &input.settings {
        if std::mem::replace(&mut seen[id as usize], true) {
            return Err("duplicate setting");
        }
        bytes.extend_from_slice(&u16::from(id).to_be_bytes());
        bytes.extend_from_slice(&value.to_be_bytes());
    }
    let size = (bytes.len() - 9) as u32;
    bytes[..3].copy_from_slice(&size.to_be_bytes()[1..]);
    Ok(bytes)
}
