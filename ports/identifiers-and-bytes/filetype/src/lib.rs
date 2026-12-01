//! Detect JPEG, PNG and GIF signatures.
//!
//! ```rust
//! use filetype_image_signature::{image_signature, Input};
//! let input: Input = serde_json::from_str(r##"{"data":[137,80,78,71,13,10]}"##)?;
//! let result = image_signature(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""image/png""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub data: Vec<u8>,
}

/// Matches these three filetype detectors in header bytes and returns a MIME type or null.
pub fn image_signature(input: &Input) -> Result<Option<&'static str>, &'static str> {
    let b = &input.data;
    Ok(if b.starts_with(&[255, 216, 255]) {
        Some("image/jpeg")
    } else if b.starts_with(b"\x89PNG") {
        Some("image/png")
    } else if b.starts_with(b"GIF") {
        Some("image/gif")
    } else {
        None
    })
}
