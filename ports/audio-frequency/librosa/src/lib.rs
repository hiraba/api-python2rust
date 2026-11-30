//! Convert frequencies to Slaney or HTK mel units.
//!
//! ```rust
//! use librosa_mel::{hz_to_mel, Input};
//! let input: Input = serde_json::from_str(r#"{"hz":[0,100,1000,6400],"htk":false}"#)?;
//! let result = hz_to_mel(&input)?;
//! let expected = [0.0,1.5,14.999999999999998,42.0];
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (*a-b).abs() < 1e-9));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub hz: Vec<f64>,
    pub htk: bool,
}

/// Processes nonnegative frequencies in hertz using either mel convention.
pub fn hz_to_mel(input: &Input) -> Result<Vec<f64>, &'static str> {
    input
        .hz
        .iter()
        .map(|&hz| {
            if hz < 0.0 {
                return Err("Frequency must be nonnegative");
            }
            Ok(if input.htk {
                2595.0 * (1.0 + hz / 700.0).log10()
            } else if hz < 1000.0 {
                hz / (200.0 / 3.0)
            } else {
                15.0 + (hz / 1000.0).ln() / (6.4_f64.ln() / 27.0)
            })
        })
        .collect()
}
