//! Simulate a PID controller.
//!
//! ```rust
//! use simple_pid_controller_outputs::{controller_outputs, Input};
//! let input: Input = serde_json::from_str(r##"{"gains":[1,0.25,0.1],"setpoint":3,"limits":[-5,5],"samples":[[0,1],[2,0.5],[4,1]]}"##)?;
//! let result = controller_outputs(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[3.75,1.475,-0.575]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs() <= 1e-12 * b.abs().max(1.0)));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub gains: [f64; 3],
    pub setpoint: f64,
    pub limits: [f64; 2],
    pub samples: Vec<[f64; 2]>,
}

/// Uses explicit positive time steps, derivative on measurement, and integral/output clamping.
pub fn controller_outputs(input: &Input) -> Result<Vec<f64>, &'static str> {
    let [lo, hi] = input.limits;
    if lo > hi {
        return Err("invalid limits");
    }
    let [kp, ki, kd] = input.gains;
    let mut i = 0f64.clamp(lo, hi);
    let mut last = None;
    input
        .samples
        .iter()
        .map(|&[y, dt]| {
            if dt <= 0. {
                return Err("time step must be positive");
            }
            let err = input.setpoint - y;
            i = (i + ki * err * dt).clamp(lo, hi);
            let d = -kd * (y - last.unwrap_or(y)) / dt;
            last = Some(y);
            let output = (kp * err + i + d).clamp(lo, hi);
            if !output.is_finite() {
                return Err("nonfinite output");
            }
            Ok(output)
        })
        .collect()
}
