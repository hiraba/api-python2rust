//! Convert digital storage quantities.
//!
//! ```rust
//! use bitmath_unit_conversion::{unit_conversion, Input};
//! let input: Input = serde_json::from_str(r##"{"source":"KiB","target":"kB","values":[1,1.5,10]}"##)?;
//! let result = unit_conversion(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[1.024,1.536,10.24]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs() <= 1e-12 * b.abs().max(1.0)));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub values: Vec<f64>,
    pub source: String,
    pub target: String,
}

/// Converts between bits, bytes, kB, MB, GB, KiB, MiB and GiB, preserving fractional quantities.
pub fn unit_conversion(input: &Input) -> Result<Vec<f64>, &'static str> {
    let scale = |unit: &str| match unit {
        "Bit" => Ok(1.),
        "Byte" => Ok(8.),
        "kB" => Ok(8000.),
        "MB" => Ok(8e6),
        "GB" => Ok(8e9),
        "KiB" => Ok(8192.),
        "MiB" => Ok(8388608.),
        "GiB" => Ok(8589934592.),
        _ => Err("unknown storage unit"),
    };
    let ratio = scale(&input.source)? / scale(&input.target)?;
    input
        .values
        .iter()
        .map(|v| {
            let n = v * ratio;
            if n.is_finite() {
                Ok(n)
            } else {
                Err("result outside finite range")
            }
        })
        .collect()
}
