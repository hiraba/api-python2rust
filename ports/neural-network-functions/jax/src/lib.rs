//! Compute stable log-softmax scores.
//!
//! ```rust
//! use jax_log_softmax::{log_softmax, Input};
//! let input: Input = serde_json::from_str(r##"{"logits":[1,2,3]}"##)?;
//! let result = log_softmax(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[-2.40760596444438,-1.4076059644443801,-0.40760596444438024]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs()<1e-12));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub logits: Vec<f64>,
}

/// Normalizes one nonempty vector of finite logits in double precision.
pub fn log_softmax(input: &Input) -> Result<Vec<f64>, &'static str> {
    let m = input
        .logits
        .iter()
        .copied()
        .reduce(f64::max)
        .ok_or("empty logits")?;
    let log_sum = input.logits.iter().map(|v| (v - m).exp()).sum::<f64>().ln();
    let out: Vec<_> = input.logits.iter().map(|v| (v - m) - log_sum).collect();
    if out.iter().any(|v| !v.is_finite()) {
        return Err("result exceeds numeric range");
    }
    Ok(out)
}
