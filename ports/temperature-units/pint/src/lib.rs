//! Convert absolute temperatures between units.
//!
//! ```rust
//! use pint_temperature::{convert_temperature, Input};
//! let input: Input = serde_json::from_str(r##"{"value":0,"source":"degC","target":"K"}"##)?;
//! let result = convert_temperature(&input)?;
//! assert!((result - 273.15).abs() < 1e-10);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub value: f64,
    pub source: String,
    pub target: String,
}

/// Converts scalar kelvin, degree Celsius and degree Fahrenheit values using Pint’s K, degC and degF unit names.
pub fn convert_temperature(input: &Input) -> Result<f64, &'static str> {
    let kelvin = match input.source.as_str() {
        "K" => input.value,
        "degC" => input.value + 273.15,
        "degF" => (input.value - 32.0) * 5.0 / 9.0 + 273.15,
        _ => return Err("unknown temperature unit"),
    };
    let result = match input.target.as_str() {
        "K" => kelvin,
        "degC" => kelvin - 273.15,
        "degF" => (kelvin - 273.15) * 9.0 / 5.0 + 32.0,
        _ => return Err("unknown temperature unit"),
    };
    let result = if input.source == input.target {
        input.value
    } else {
        result
    };
    if !result.is_finite() {
        return Err("temperature overflow");
    }
    Ok(result)
}
