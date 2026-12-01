//! Encode interleaved signed PCM16 audio.
//!
//! ```rust
//! use soundfile_pcm16_bytes::{pcm16_bytes, Input};
//! let input: Input = serde_json::from_str(r##"{"frames":[[0,32767],[-32768,-1]]}"##)?;
//! let result = pcm16_bytes(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[0,0,255,127,0,128,255,255]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub frames: Vec<Vec<i16>>,
}

/// Encodes equal-width nonempty channel frames as headerless little-endian PCM16 data.
pub fn pcm16_bytes(input: &Input) -> Result<Vec<u8>, &'static str> {
    let channels = input.frames.first().map_or(0, Vec::len);
    if channels == 0 || input.frames.iter().any(|row| row.len() != channels) {
        return Err("expected equal-width nonempty frames");
    }
    Ok(input
        .frames
        .iter()
        .flatten()
        .flat_map(|v| v.to_le_bytes())
        .collect())
}
