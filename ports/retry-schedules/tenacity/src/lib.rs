//! Deterministic clamped exponential waiting times indexed by one-based attempts.
//!
//! ```rust
//! use tenacity_wait::{wait_exponential, Input};
//! let input: Input = serde_json::from_str(r###"{"attempts":[1,2,3,4],"multiplier":0.5,"max":3}"###)?;
//! let result = wait_exponential(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub attempts: Vec<u32>,
    pub multiplier: Option<f64>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub exp_base: Option<f64>,
}
pub fn wait_exponential(i: &Input) -> Result<Vec<f64>, &'static str> {
    let multiplier = i.multiplier.unwrap_or(1.0);
    let base = i.exp_base.unwrap_or(2.0);
    let lo = i.min.unwrap_or(0.0);
    // Tenacity uses half of sys.maxsize on the 64-bit reference platform.
    let hi = i.max.unwrap_or((i64::MAX / 2) as f64);
    if [multiplier, base, lo, hi]
        .iter()
        .any(|n| !n.is_finite() || *n < 0.0)
        || lo > hi
    {
        return Err("Expected finite nonnegative parameters and min <= max");
    }
    i.attempts
        .iter()
        .map(|a| {
            let exp = a.checked_sub(1).ok_or("Attempts start at one")?;
            let delay = if multiplier == 0.0 {
                0.0
            } else {
                multiplier * base.powf(f64::from(exp))
            };
            Ok(delay.clamp(lo, hi))
        })
        .collect()
}
