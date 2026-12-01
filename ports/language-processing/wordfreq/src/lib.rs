//! Convert word-frequency scales.
//!
//! ```rust
//! use wordfreq_zipf_frequency::{zipf_frequency, Input};
//! let input: Input = serde_json::from_str(r##"{"direction":"frequency","values":[0,3,6,9]}"##)?;
//! let result = zipf_frequency(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[1e-09,1e-06,0.001,1.0]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs() <= 1e-12 * b.abs().max(1.0)));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub direction: String,
    pub values: Vec<f64>,
}

/// Converts between proportions and logarithmic Zipf values for one or more frequencies.
pub fn zipf_frequency(input: &Input) -> Result<Vec<f64>, &'static str> {
    if !matches!(input.direction.as_str(), "zipf" | "frequency") {
        return Err("invalid direction");
    }
    input
        .values
        .iter()
        .map(|&x| {
            let y = match input.direction.as_str() {
                "frequency" => (10f64).powf(x) / 1e9,
                "zipf" if x > 0. => x.log10() + 9.,
                _ => return Err("invalid direction or nonpositive frequency"),
            };
            if !y.is_finite() {
                return Err("result exceeds numeric range");
            }
            Ok(y)
        })
        .collect()
}
