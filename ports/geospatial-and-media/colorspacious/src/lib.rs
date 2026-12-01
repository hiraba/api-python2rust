//! Convert CIELAB to CIE XYZ.
//!
//! ```rust
//! use colorspacious_lab_xyz::{lab_xyz, Input};
//! let input: Input = serde_json::from_str(r##"{"lab":[50,10,-20]}"##)?;
//! let result = lab_xyz(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[19.418157485951212,18.418651851244416,32.59652277961376]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs() <= 1e-12 * b.abs().max(1.0)));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub lab: [f64; 3],
}

/// Uses the D65 two-degree reference white and the XYZ100 scale.
pub fn lab_xyz(input: &Input) -> Result<Vec<f64>, &'static str> {
    let [l, a, b] = input.lab;
    let y = (l + 16.0) / 116.0;
    let inv = |t: f64| {
        if t > 6.0 / 29.0 {
            t.powi(3)
        } else {
            3. * (6.0_f64 / 29.0).powi(2) * (t - 4.0 / 29.0)
        }
    };
    let values = vec![
        95.047 * inv(y + a / 500.),
        100. * inv(y),
        108.883 * inv(y - b / 200.),
    ];
    if values.iter().any(|v| !v.is_finite()) {
        return Err("result exceeds numeric range");
    }
    Ok(values)
}
