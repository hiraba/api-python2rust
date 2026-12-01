//! Encode Web Mercator tile coordinates as a quadkey.
//!
//! ```rust
//! use morecantile_quadkey::{quadkey, Input};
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
    pub z: u8,
}

/// Accepts in-range x and y coordinates at zoom levels 1 through 24.
pub fn quadkey(input: &Input) -> Result<String, &'static str> {
    if !(1..=24).contains(&input.z) || input.x >= 1 << input.z || input.y >= 1 << input.z {
        return Err("invalid tile coordinates");
    }
    Ok((0..input.z)
        .rev()
        .map(|i| char::from(b'0' + (((input.x >> i) & 1) + 2 * ((input.y >> i) & 1)) as u8))
        .collect())
}
