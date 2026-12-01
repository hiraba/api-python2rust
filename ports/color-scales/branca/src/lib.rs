//! Interpolate a piecewise RGBA color ramp.
//!
//! ```rust
//! use branca_color_ramp::{color_ramp, Input};
//! let input: Input = serde_json::from_str(r##"{"stops":[0,1],"colors":[[0,0,0,255],[255,128,0,127]],"values":[0,0.5,1]}"##)?;
//! let result = color_ramp(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[[0,0,0,255],[127,64,0,191],[255,128,0,127]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub stops: Vec<f64>,
    pub colors: Vec<[u8; 4]>,
    pub values: Vec<f64>,
}

/// Accepts strictly increasing stops with 8-bit RGBA colors. Values outside the domain use endpoint colors.
pub fn color_ramp(input: &Input) -> Result<Vec<[u8; 4]>, &'static str> {
    let x = &input.stops;
    if x.len() < 2 || x.len() != input.colors.len() || x.windows(2).any(|v| v[0] >= v[1]) {
        return Err("expected matching colors and increasing stops");
    }
    Ok(input
        .values
        .iter()
        .map(|&v| {
            let j = x.partition_point(|&s| s < v);
            if j == 0 {
                return input.colors[0];
            }
            if j == x.len() {
                return input.colors[j - 1];
            }
            let t = (v - x[j - 1]) / (x[j] - x[j - 1]);
            std::array::from_fn(|k| {
                let a = f64::from(input.colors[j - 1][k]) / 255.;
                let b = f64::from(input.colors[j][k]) / 255.;
                ((a * (1. - t) + b * t) * 255.9999) as u8
            })
        })
        .collect())
}
