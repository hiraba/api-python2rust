//! Evaluate a SISO transfer function.
//!
//! ```rust
//! use control_transfer_response::{transfer_response, Input};
//! let input: Input = serde_json::from_str(r##"{"numerator":[1],"denominator":[1,1],"point":[0,1]}"##)?;
//! let result = transfer_response(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[0.5,-0.5]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs() <= 1e-12 * b.abs().max(1.0)));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub numerator: Vec<f64>,
    pub denominator: Vec<f64>,
    pub point: [f64; 2],
}

/// Evaluates real-coefficient numerator and denominator polynomials in descending powers at a complex point, returning real and imaginary components.
pub fn transfer_response(input: &Input) -> Result<Vec<f64>, &'static str> {
    if input.numerator.is_empty() || input.denominator.is_empty() {
        return Err("empty polynomial");
    }
    let [x, y] = input.point;
    let eval = |coeffs: &[f64]| {
        coeffs
            .iter()
            .fold((0., 0.), |(a, b), c| (a * x - b * y + c, a * y + b * x))
    };
    let (a, b) = eval(&input.numerator);
    let (c, d) = eval(&input.denominator);
    let scale = c.abs().max(d.abs());
    if scale == 0. {
        return Err("pole or zero denominator");
    }
    let (u, v) = (c / scale, d / scale);
    let n = u * u + v * v;
    let (re, im) = (
        (a / scale * u + b / scale * v) / n,
        (b / scale * u - a / scale * v) / n,
    );
    if !re.is_finite() || !im.is_finite() {
        return Err("result outside numeric range");
    }
    Ok(vec![re, im])
}
