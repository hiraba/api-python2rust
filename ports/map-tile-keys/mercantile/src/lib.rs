//! Encode map tile coordinates as a quadkey.
//!
//! ```rust
//! use mercantile_quadkey::{quadkey, Input};
//! let input: Input = serde_json::from_str(r##"{"x":3,"y":5,"z":3}"##)?;
//! let result = quadkey(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""213""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub x: u32,
    pub y: u32,
    pub z: u32,
}

/// Accepts valid XYZ tile coordinates at zoom 0–32, with the root tile encoded as an empty string.
pub fn quadkey(input: &Input) -> Result<String, &'static str> {
    if input.z > 32
        || u64::from(input.x) >= 1u64 << input.z
        || u64::from(input.y) >= 1u64 << input.z
    {
        return Err("coordinates outside zoom level");
    }
    Ok((0..input.z)
        .rev()
        .map(|bit| {
            let digit = ((input.x >> bit) & 1) + 2 * ((input.y >> bit) & 1);
            char::from(b'0' + digit as u8)
        })
        .collect())
}
