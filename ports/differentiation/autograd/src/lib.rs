//! Evaluate a polynomial derivative.
//!
//! ```rust
//! use autograd_polynomial_gradient::{polynomial_gradient, Input};
//! let input: Input = serde_json::from_str(r##"{"coefficients":[2,-3,0,4],"points":[-1,0,2]}"##)?;
//! let result = polynomial_gradient(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[9.0,-3.0,45.0]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs()<1e-12));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub coefficients: Vec<f64>,
    pub points: Vec<f64>,
}

/// Evaluates the derivative from ascending-power coefficients at each supplied point using Horner's method.
pub fn polynomial_gradient(input: &Input) -> Result<Vec<f64>, &'static str> {
    if input.coefficients.is_empty() {
        return Err("expected polynomial coefficients");
    }
    input
        .points
        .iter()
        .map(|x| {
            let value = input
                .coefficients
                .iter()
                .enumerate()
                .skip(1)
                .rev()
                .fold(0.0, |acc, (i, c)| acc * x + i as f64 * c);
            if value.is_finite() {
                Ok(value)
            } else {
                Err("derivative exceeds numeric range")
            }
        })
        .collect()
}
