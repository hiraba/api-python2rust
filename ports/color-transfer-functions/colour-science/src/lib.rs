//! Decode nonlinear sRGB to linear light.
//!
//! ```rust
//! use colour_srgb_linear::{linear_srgb, Input};
//! let input: Input = serde_json::from_str(r##"{"channels":[0,1]}"##)?;
//! let result = linear_srgb(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[0.0,1.0]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs()<1e-12));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub channels: Vec<f64>,
}

/// Applies the standard sRGB electro-optical transfer function to normalized input channels in [0, 1].
pub fn linear_srgb(input: &Input) -> Result<Vec<f64>, &'static str> {
    input
        .channels
        .iter()
        .map(|&v| {
            if !(0.0..=1.0).contains(&v) {
                return Err("channel outside [0,1]");
            }
            Ok(if v <= 12.92 * 0.0031308 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            })
        })
        .collect()
}
