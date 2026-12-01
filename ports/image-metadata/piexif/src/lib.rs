//! Encode an EXIF UserComment payload.
//!
//! ```rust
//! use piexif_user_comment::{user_comment, Input};
//! let input: Input = serde_json::from_str(r##"{"text":"雪😀","encoding":"unicode"}"##)?;
//! let result = user_comment(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[85,78,73,67,79,68,69,0,150,234,216,61,222,0]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
    pub encoding: String,
}

/// Supports ASCII and big-endian UTF-16 with the corresponding eight-byte EXIF prefix.
pub fn user_comment(input: &Input) -> Result<Vec<u8>, &'static str> {
    let mut out = Vec::new();
    match input.encoding.as_str() {
        "ascii" => {
            out.extend(b"ASCII\0\0\0");
            out.extend(
                input
                    .text
                    .chars()
                    .map(|c| if c.is_ascii() { c as u8 } else { b'?' }),
            );
        }
        "unicode" => {
            out.extend(b"UNICODE\0");
            for unit in input.text.encode_utf16() {
                out.extend(unit.to_be_bytes());
            }
        }
        _ => return Err("unknown comment encoding"),
    }
    Ok(out)
}
