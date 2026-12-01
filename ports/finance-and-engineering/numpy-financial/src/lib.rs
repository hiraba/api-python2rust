//! Discount a cash-flow series.
//!
//! ```rust
//! use numpy_financial_net_present_value::{net_present_value, Input};
//! let input: Input = serde_json::from_str(r##"{"rate":0.1,"flows":[-100,60,60]}"##)?;
//! let result = net_present_value(&input)?;
//! assert!((result - 4.132231404958667).abs() < 1e-10);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub rate: f64,
    pub flows: Vec<f64>,
}

/// The first cash flow occurs at time zero. Rates must exceed −1.
pub fn net_present_value(input: &Input) -> Result<f64, &'static str> {
    if input.rate <= -1.0 {
        return Err("rate must exceed -1");
    }
    let result = input
        .flows
        .iter()
        .rev()
        .fold(0., |later, flow| flow + later / (1. + input.rate));
    if !result.is_finite() {
        return Err("result outside numeric range");
    }
    Ok(result)
}
