//! Encode Zarr array chunk keys.
//!
//! ```rust
//! use zarr_chunk_keys::{chunk_key, Input};
//! let input: Input = serde_json::from_str(r##"{"encoding":"default","separator":"/","coords":[1,0,12]}"##)?;
//! let result = chunk_key(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""c/1/0/12""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub encoding: String,
    pub separator: String,
    pub coords: Vec<u64>,
}

/// Supports default and v2 encodings with dot or slash separators, including scalar arrays and nonnegative integer chunk coordinates.
pub fn chunk_key(input: &Input) -> Result<String, &'static str> {
    if !matches!(input.separator.as_str(), "." | "/") {
        return Err("separator must be dot or slash");
    }
    let coords: Vec<_> = input.coords.iter().map(u64::to_string).collect();
    let suffix = coords.join(&input.separator);
    match (input.encoding.as_str(), coords.is_empty()) {
        ("default", true) => Ok("c".into()),
        ("default", false) => Ok(format!("c{}{suffix}", input.separator)),
        ("v2", true) => Ok("0".into()),
        ("v2", false) => Ok(suffix),
        _ => Err("unknown chunk key encoding"),
    }
}
