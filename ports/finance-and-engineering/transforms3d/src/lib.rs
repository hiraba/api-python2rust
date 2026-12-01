//! Convert static XYZ Euler angles to a quaternion.
//!
//! ```rust
//! use transforms3d_euler_quaternion::{euler_quaternion, Input};
//! let input: Input = serde_json::from_str(r##"{"angles":[0.2,-0.5,0.7]}"##)?;
//! let result = euler_quaternion(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[0.8971535362136324,0.17527582702373243,-0.19807502457054757,0.3537798772710203]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs() <= 1e-12 * b.abs().max(1.0)));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub angles: [f64; 3],
}

/// Takes three angles in radians and returns quaternion components in w, x, y, z order.
pub fn euler_quaternion(input: &Input) -> Result<Vec<f64>, &'static str> {
    let [(sx, cx), (sy, cy), (sz, cz)] = input.angles.map(|v| (v / 2.).sin_cos());
    Ok(vec![
        cx * cy * cz + sx * sy * sz,
        sx * cy * cz - cx * sy * sz,
        cx * sy * cz + sx * cy * sz,
        cx * cy * sz - sx * sy * cz,
    ])
}
