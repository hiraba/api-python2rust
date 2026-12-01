//! Sample points on a cubic Bézier curve.
//!
//! ```rust
//! use svgpathtools_cubic::{sample_curve, Input};
//! let input: Input = serde_json::from_str(r##"{"control":[[0,0],[0,2],[2,2],[2,0]],"parameters":[0,0.5,1]}"##)?;
//! let result = sample_curve(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[[0.0,0.0],[1.0,1.5],[2.0,0.0]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub control: [[f64; 2]; 4],
    pub parameters: Vec<f64>,
}

/// Uses four SVG control points and arbitrary sample parameters in [0, 1], preserving sample order.
pub fn sample_curve(input: &Input) -> Result<Vec<[f64; 2]>, &'static str> {
    let [a, b, c, d] = input.control;
    input
        .parameters
        .iter()
        .map(|&t| {
            if !(0.0..=1.0).contains(&t) {
                return Err("parameter outside [0,1]");
            }
            let point = std::array::from_fn(|i| {
                let cubic = -a[i] + 3.0 * b[i] - 3.0 * c[i] + d[i];
                let quadratic = 3.0 * a[i] - 6.0 * b[i] + 3.0 * c[i];
                ((cubic * t + quadratic) * t + 3.0 * (b[i] - a[i])) * t + a[i]
            });
            if point.iter().all(|v| v.is_finite()) {
                Ok(point)
            } else {
                Err("coordinate overflow")
            }
        })
        .collect()
}
