//! Convert an axis-angle rotation to a matrix.
//!
//! ```rust
//! use pytransform3d_axis_angle::{axis_angle, Input};
//! let input: Input = serde_json::from_str(r##"{"axis":[0,0,2],"angle":1.5}"##)?;
//! let result = axis_angle(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[0.0707372016677029,-0.9974949866040544,0.0,0.9974949866040544,0.0707372016677029,0.0,0.0,0.0,1.0]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs()<1e-12));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub axis: [f64; 3],
    pub angle: f64,
}

/// Returns nine row-major elements for a 3D axis and an angle in radians.
pub fn axis_angle(input: &Input) -> Result<Vec<f64>, &'static str> {
    let [x, y, z] = input.axis;
    let n = x.hypot(y).hypot(z);
    if n == 0.0 {
        return Ok(vec![1., 0., 0., 0., 1., 0., 0., 0., 1.]);
    }
    let (x, y, z) = (x / n, y / n, z / n);
    let (s, c) = input.angle.sin_cos();
    let d = 1.0 - c;
    Ok(vec![
        c + x * x * d,
        x * y * d - z * s,
        x * z * d + y * s,
        y * x * d + z * s,
        c + y * y * d,
        y * z * d - x * s,
        z * x * d - y * s,
        z * y * d + x * s,
        c + z * z * d,
    ])
}
