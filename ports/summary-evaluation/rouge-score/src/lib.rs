//! Score summaries with ROUGE-L.
//!
//! ```rust
//! use rouge_l_score::{rouge_l, Input};
//! let input: Input = serde_json::from_str(r##"{"target":"a small red boat","prediction":"a red boat"}"##)?;
//! let result = rouge_l(&input)?;
//! assert!((result - 0.8571428571428571).abs() < 1e-10);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub target: String,
    pub prediction: String,
}

/// Computes the unstemmed ROUGE-L F measure with lowercase ASCII alphanumeric tokens. Each text supports up to 2048 tokens.
pub fn rouge_l(input: &Input) -> Result<f64, &'static str> {
    let target = input.target.to_lowercase();
    let prediction = input.prediction.to_lowercase();
    let tokens = |c: char| !c.is_ascii_alphanumeric();
    let left: Vec<_> = target.split(tokens).filter(|s| !s.is_empty()).collect();
    let right: Vec<_> = prediction.split(tokens).filter(|s| !s.is_empty()).collect();
    if left.len().max(right.len()) > 2048 {
        return Err("text exceeds 2048 tokens");
    }
    if left.is_empty() || right.is_empty() {
        return Ok(0.0);
    }
    let mut lcs = vec![0; right.len() + 1];
    for a in &left {
        let mut diagonal = 0;
        for (i, b) in right.iter().enumerate() {
            let old = lcs[i + 1];
            lcs[i + 1] = if a == b {
                diagonal + 1
            } else {
                lcs[i].max(old)
            };
            diagonal = old;
        }
    }
    Ok(2.0 * lcs[right.len()] as f64 / (left.len() + right.len()) as f64)
}
