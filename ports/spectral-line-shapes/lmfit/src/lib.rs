//! Evaluate an area-normalized Gaussian line shape.
//!
//! ```rust
//! use lmfit_gaussian::{gaussian, Input};
//! let input: Input = serde_json::from_str(r##"{"x":[-1,0,1],"center":0,"sigma":1,"amplitude":1}"##)?;
//! let result = gaussian(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[0.24197072451914337,0.3989422804014327,0.24197072451914337]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs()<1e-12));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub x: Vec<f64>,
    pub center: f64,
    pub sigma: f64,
    pub amplitude: f64,
}

/// Computes samples for a center, positive sigma and signed integrated amplitude. Includes lmfit’s small-denominator floor.
pub fn gaussian(input: &Input) -> Result<Vec<f64>, &'static str> {
    if input.sigma <= 0.0 {
        return Err("sigma must be positive");
    }
    let scale = input.amplitude / (std::f64::consts::TAU.sqrt() * input.sigma).max(1e-15);
    let denom = (2.0 * input.sigma.powi(2)).max(1e-15);
    input
        .x
        .iter()
        .map(|v| {
            let y = scale * (-(v - input.center).powi(2) / denom).exp();
            if y.is_finite() {
                Ok(y)
            } else {
                Err("nonfinite line shape")
            }
        })
        .collect()
}
