//! Quantize normalized floating-point image samples.
//!
//! ```rust
//! use imageio_quantize::{quantize, Input};
//! let input: Input = serde_json::from_str(r##"{"pixels":[0,0.25,0.5,0.75,1],"bits":8}"##)?;
//! let result = quantize(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[0,64,127,191,255]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub pixels: Vec<f64>,
    pub bits: u8,
}

/// Converts a nonempty flat list of float64 samples in [0,1] to eight- or sixteen-bit intensities using ImageIO rounding.
pub fn quantize(input: &Input) -> Result<Vec<u16>, &'static str> {
    if !matches!(input.bits, 8 | 16) || input.pixels.is_empty() {
        return Err("expected samples and 8 or 16 bits");
    }
    let max = f64::from((1u32 << input.bits) - 1);
    input
        .pixels
        .iter()
        .map(|&v| {
            if (0.0..=1.0).contains(&v) {
                Ok((v * max + 0.499999999) as u16)
            } else {
                Err("sample outside [0,1]")
            }
        })
        .collect()
}
