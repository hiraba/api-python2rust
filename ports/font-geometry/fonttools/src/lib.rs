//! Find tight bounds of a cubic Bézier segment.
//!
//! ```rust
//! use fonttools_curve_bounds::{cubic_bounds, Input};
//! let input: Input = serde_json::from_str(r#"{"points":[[0,0],[0,100],[100,100],[100,0]]}"#)?;
//! let result = cubic_bounds(&input)?;
//! assert!(result.iter().zip([0.0, -0.0, 100.0, 75.0]).all(|(a,b)| (*a-b).abs() < 1e-9));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn roots(a: f64, b: f64, c: f64) -> [Option<f64>; 2] {
    if a.abs() < 1e-10 {
        return [if b.abs() < 1e-10 { None } else { Some(-c / b) }, None];
    }
    let disc = b * b - 4. * a * c;
    if disc < 0. {
        return [None, None];
    }
    let root = disc.sqrt();
    [Some((-b + root) / (2. * a)), Some((-b - root) / (2. * a))]
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub points: [[f64; 2]; 4],
}

/// Four planar control points yield [min_x, min_y, max_x, max_y]. Coordinates must have magnitude at most one million. Uses FontTools' root tolerance.
pub fn cubic_bounds(input: &Input) -> Result<[f64; 4], &'static str> {
    if input.points.iter().flatten().any(|v| v.abs() > 1e6) {
        return Err("Coordinate outside supported range");
    }
    let mut bounds = [0.; 4];
    for axis in 0..2 {
        let [p, q, r, s] = input.points.map(|pt| pt[axis]);
        let a = s - 3. * r + 3. * q - p;
        let b = 3. * (r - 2. * q + p);
        let c = 3. * (q - p);
        let mut lo = p.min(s);
        let mut hi = p.max(s);
        for t in roots(3. * a, 2. * b, c)
            .into_iter()
            .flatten()
            .filter(|t| (0.0..1.0).contains(t))
        {
            let v = ((a * t + b) * t + c) * t + p;
            lo = lo.min(v);
            hi = hi.max(v);
        }
        bounds[axis] = lo;
        bounds[axis + 2] = hi;
    }
    Ok(bounds)
}
