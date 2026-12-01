//! Sample standard animation easing curves.
//!
//! ```rust
//! use pytweening_easing::{easing, Input};
//! let input: Input = serde_json::from_str(r##"{"curve":"easeInOutSine","times":[0,0.25,0.5,1]}"##)?;
//! let result = easing(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[-0.0,0.1464466094067262,0.49999999999999994,1.0]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs()<1e-12));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub curve: String,
    pub times: Vec<f64>,
}

/// Supports easeInQuad, easeOutCubic, easeInOutSine and linear at normalized time samples.
pub fn easing(input: &Input) -> Result<Vec<f64>, &'static str> {
    let curve: fn(f64) -> f64 = match input.curve.as_str() {
        "linear" => |x| x,
        "easeInQuad" => |x| x * x,
        "easeOutCubic" => |x| 1.0 - (1.0 - x).powi(3),
        "easeInOutSine" => |x| (1.0 - (std::f64::consts::PI * x).cos()) / 2.0,
        _ => return Err("unknown easing function"),
    };
    input
        .times
        .iter()
        .map(|&x| {
            if (0.0..=1.0).contains(&x) {
                Ok(curve(x))
            } else {
                Err("time outside [0,1]")
            }
        })
        .collect()
}
