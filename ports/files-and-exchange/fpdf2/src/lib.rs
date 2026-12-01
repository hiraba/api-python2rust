//! Convert PDF layout lengths to points.
//!
//! ```rust
//! use fpdf2_points::{points, Input};
//! let input: Input = serde_json::from_str(r##"{"unit":"mm","values":[0,25.4,210]}"##)?;
//! let result = points(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[0.0,72.0,595.2755905511812]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs() <= 1e-12 * b.abs().max(1.0)));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub unit: String,
    pub values: Vec<f64>,
}

/// Supports point, millimetre, centimetre and inch units using fpdf2's scale factors.
pub fn points(input: &Input) -> Result<Vec<f64>, &'static str> {
    let factor = match input.unit.as_str() {
        "pt" => 1.,
        "mm" => 72. / 25.4,
        "cm" => 72. / 2.54,
        "in" => 72.,
        _ => return Err("unknown PDF unit"),
    };
    input
        .values
        .iter()
        .map(|x| {
            let v = x * factor;
            if v.is_finite() {
                Ok(v)
            } else {
                Err("length overflow")
            }
        })
        .collect()
}
