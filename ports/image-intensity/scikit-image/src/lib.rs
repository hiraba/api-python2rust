//! Rescale and clip floating-point pixel intensities.
//!
//! ```rust
//! use skimage_intensity::{rescale, Input};
//! let input: Input = serde_json::from_str(r#"{"pixels":[0,50,100,150],"in_range":[0,100],"out_range":[0,1]}"#)?;
//! let result = rescale(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#"[0.0,0.5,1.0,1.0]"#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub pixels: Vec<f64>,
    pub in_range: [f64; 2],
    pub out_range: [f64; 2],
}

/// Supply explicit finite increasing or equal input and output limits. Constant input ranges clip directly into the output range.
pub fn rescale(input: &Input) -> Result<Vec<f64>, &'static str> {
    let [lo, hi] = input.in_range;
    let [out_lo, out_hi] = input.out_range;
    if hi < lo || out_hi < out_lo {
        return Err("Ranges must be ordered");
    }
    if hi == lo {
        return Ok(vec![lo.clamp(out_lo, out_hi); input.pixels.len()]);
    }
    if !(hi - lo).is_finite() || !(out_hi - out_lo).is_finite() {
        return Err("Range exceeds float64 span");
    }
    Ok(input
        .pixels
        .iter()
        .map(|&p| (p.clamp(lo, hi) - lo) / (hi - lo) * (out_hi - out_lo) + out_lo)
        .collect())
}
