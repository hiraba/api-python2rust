//! Measure areas of 3D mesh triangles.
//!
//! ```rust
//! use trimesh_triangle_area::{triangle_areas, Input};
//! let input: Input = serde_json::from_str(r##"{"triangles":[[[0,0,0],[3,0,0],[0,4,0]]]}"##)?;
//! let result = triangle_areas(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[6.0]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs()<1e-12));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub triangles: Vec<[[f64; 3]; 3]>,
}

/// Accepts triples of Cartesian 3D vertices and returns the area of each triangle, including zero for collinear vertices.
pub fn triangle_areas(input: &Input) -> Result<Vec<f64>, &'static str> {
    input
        .triangles
        .iter()
        .map(|&[a, b, c]| {
            let u = std::array::from_fn::<_, 3, _>(|i| b[i] - a[i]);
            let v = std::array::from_fn::<_, 3, _>(|i| c[i] - a[i]);
            let cross = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            let area = 0.5 * cross[0].hypot(cross[1]).hypot(cross[2]);
            if area.is_finite() {
                Ok(area)
            } else {
                Err("triangle area overflow")
            }
        })
        .collect()
}
