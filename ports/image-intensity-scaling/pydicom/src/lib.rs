//! Apply a DICOM modality rescale.
//!
//! ```rust
//! use pydicom_rescale::{rescale_pixels, Input};
//! let input: Input = serde_json::from_str(r##"{"pixels":[0,512,1024],"slope":1,"intercept":-1024}"##)?;
//! let result = rescale_pixels(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[-1024.0,-512.0,0.0]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs()<1e-12));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub pixels: Vec<i32>,
    pub slope: f64,
    pub intercept: f64,
}

/// Applies RescaleSlope and RescaleIntercept to integer pixel samples and returns floating-point intensities. This endpoint accepts explicit coefficients.
pub fn rescale_pixels(input: &Input) -> Result<Vec<f64>, &'static str> {
    input
        .pixels
        .iter()
        .map(|&p| {
            let value = f64::from(p) * input.slope + input.intercept;
            if value.is_finite() {
                Ok(value)
            } else {
                Err("pixel value overflow")
            }
        })
        .collect()
}
