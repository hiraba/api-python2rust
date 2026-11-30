//! Apply a sequence of PDF coordinate transforms.
//!
//! ```rust
//! use pypdf_transform::{transform, Input};
//! let input: Input = serde_json::from_str(r#"{"operations":[{"op":"scale","x":2,"y":3},{"op":"translate","x":1,"y":-1}],"points":[[1,2],[0,0]]}"#)?;
//! let result = transform(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[[3.0,5.0],[1.0,-1.0]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase", deny_unknown_fields)]
pub enum Operation {
    Scale { x: f64, y: f64 },
    Rotate { degrees: f64 },
    Translate { x: f64, y: f64 },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub operations: Vec<Operation>,
    pub points: Vec<[f64; 2]>,
}

/// Accepts scale, rotate (degrees) and translate operations in application order. Returns transformed 2D points, preserving input order.
pub fn transform(input: &Input) -> Result<Vec<[f64; 2]>, &'static str> {
    let mut matrix = [1., 0., 0., 1., 0., 0.];
    for operation in &input.operations {
        let [a, b, c, d, e, f] = matrix;
        matrix = match *operation {
            Operation::Translate { x, y } => [a, b, c, d, e + x, f + y],
            Operation::Scale { x, y } => [a * x, b * y, c * x, d * y, e * x, f * y],
            Operation::Rotate { degrees } => {
                let (s, k) = degrees.to_radians().sin_cos();
                [
                    a * k - b * s,
                    a * s + b * k,
                    c * k - d * s,
                    c * s + d * k,
                    e * k - f * s,
                    e * s + f * k,
                ]
            }
        };
        if !matrix.iter().all(|v| v.is_finite()) {
            return Err("Non-finite transform");
        }
    }
    let [a, b, c, d, e, f] = matrix;
    input
        .points
        .iter()
        .map(|&[x, y]| {
            let p = [x * a + y * c + e, x * b + y * d + f];
            if p.iter().all(|v| v.is_finite()) {
                Ok(p)
            } else {
                Err("Non-finite coordinate")
            }
        })
        .collect()
}
