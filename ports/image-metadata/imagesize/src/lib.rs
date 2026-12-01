//! Read dimensions from PNG and GIF headers.
//!
//! ```rust
//! use imagesize_header_dimensions::{header_dimensions, Input};
//! let input: Input = serde_json::from_str(r##"{"data":[71,73,70,56,57,97,20,0,30,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}"##)?;
//! let result = header_dimensions(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[20,30]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub data: Vec<u8>,
}

/// Reads PNG IHDR or GIF87a/GIF89a dimensions from header bytes.
pub fn header_dimensions(input: &Input) -> Result<(u32, u32), &'static str> {
    let b = &input.data;
    if b.len() >= 24 && b.starts_with(b"\x89PNG\r\n\x1a\n") && &b[12..16] == b"IHDR" {
        return Ok((
            u32::from_be_bytes(b[16..20].try_into().unwrap()),
            u32::from_be_bytes(b[20..24].try_into().unwrap()),
        ));
    }
    if b.len() >= 10 && (b.starts_with(b"GIF87a") || b.starts_with(b"GIF89a")) {
        return Ok((
            u16::from_le_bytes([b[6], b[7]]) as u32,
            u16::from_le_bytes([b[8], b[9]]) as u32,
        ));
    }
    Err("expected a PNG or GIF header")
}
