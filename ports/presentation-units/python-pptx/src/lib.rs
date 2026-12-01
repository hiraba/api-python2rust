//! Convert PowerPoint shape and font measurements.
//!
//! ```rust
//! use pptx_length::{convert_length, Input};
//! let input: Input = serde_json::from_str(r##"{"emu":914400}"##)?;
//! let result = convert_length(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[1.0,25.4,72.0,7200]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub emu: i64,
}

/// Converts a signed EMU length to inches, millimeters, points and integral centipoints.
pub fn convert_length(input: &Input) -> Result<(f64, f64, f64, i64), &'static str> {
    let emu = input.emu as f64;
    Ok((
        emu / 914400.0,
        emu / 36000.0,
        emu / 12700.0,
        input.emu.div_euclid(127),
    ))
}
