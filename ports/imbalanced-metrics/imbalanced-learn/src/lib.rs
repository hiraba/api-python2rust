//! Calculate the binary geometric mean of sensitivity and specificity.
//!
//! ```rust
//! use imblearn_gmean::{gmean, Input};
//! let input: Input = serde_json::from_str(r#"{"truth":[0,0,1,1],"prediction":[0,0,1,0]}"#)?;
//! let result = gmean(&input)?;
//! assert!((result - 0.7071067811865476).abs() < 1e-9);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub truth: Vec<u8>,
    pub prediction: Vec<u8>,
}

/// Uses binary labels 0 and 1 with average=binary. A missing class contributes zero recall.
pub fn gmean(input: &Input) -> Result<f64, &'static str> {
    if input.truth.is_empty() || input.truth.len() != input.prediction.len() {
        return Err("Expected nonempty equal-length label arrays");
    }
    let mut total = [0usize; 2];
    let mut correct = [0usize; 2];
    for (&actual, &predicted) in input.truth.iter().zip(&input.prediction) {
        if actual > 1 || predicted > 1 {
            return Err("Expected binary labels");
        }
        let k = usize::from(actual);
        total[k] += 1;
        correct[k] += usize::from(actual == predicted);
    }
    if total.contains(&0) {
        return Ok(0.0);
    }
    Ok(((correct[0] as f64 / total[0] as f64) * (correct[1] as f64 / total[1] as f64)).sqrt())
}
