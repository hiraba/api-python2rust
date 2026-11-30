//! Sample an RGB color scale.
//!
//! ```rust
//! use plotly_colorscale::{sample, Input};
//! let input: Input = serde_json::from_str(r#"{"stops":[[0,[0,0,0]],[1,[255,128,0]]],"points":[0,0.5,1]}"#)?;
//! let result = sample(&input)?;
//! let expected = [[0.0,0.0,0.0],[0.5,0.25098039215686274,0.0],[1.0,0.5019607843137255,0.0]];
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().flatten().zip(expected.iter().flatten()).all(|(a,b)| (*a-*b).abs() < 1e-9));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub stops: Vec<(f64, [u8; 3])>,
    pub points: Vec<f64>,
}

/// Specify ordered stops spanning 0 to 1 with RGB channels from 0 to 255. Returns normalized floating-point triples at the requested positions.
pub fn sample(input: &Input) -> Result<Vec<[f64; 3]>, &'static str> {
    if input.stops.first().map(|s| s.0) != Some(0.0)
        || input.stops.last().map(|s| s.0) != Some(1.0)
        || input.stops.windows(2).any(|w| w[0].0 >= w[1].0)
    {
        return Err("Stops must increase from 0 to 1");
    }
    input
        .points
        .iter()
        .map(|&x| {
            if !(0.0..=1.0).contains(&x) {
                return Err("Position outside scale");
            }
            let hi = input.stops.partition_point(|s| s.0 < x).max(1);
            let (a, left) = input.stops[hi - 1];
            let (b, right) = input.stops[hi];
            let t = (x - a) / (b - a);
            Ok(std::array::from_fn(|i| {
                (f64::from(left[i]) + (f64::from(right[i]) - f64::from(left[i])) * t) / 255.0
            }))
        })
        .collect()
}
