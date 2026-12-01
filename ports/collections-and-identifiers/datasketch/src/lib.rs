//! Compare two MinHash signatures.
//!
//! ```rust
//! use datasketch_minhash_similarity::{minhash_similarity, Input};
//! let input: Input = serde_json::from_str(r##"{"left":[2,8,4,1],"right":[2,3,4,7]}"##)?;
//! let result = minhash_similarity(&input)?;
//! assert!((result - 0.5).abs() < 1e-10);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub left: Vec<u32>,
    pub right: Vec<u32>,
}

/// Estimates Jaccard similarity from the fraction of equal slots in nonempty, same-length signatures created with the same seed.
pub fn minhash_similarity(input: &Input) -> Result<f64, &'static str> {
    if input.left.is_empty() || input.left.len() != input.right.len() {
        return Err("expected equal nonempty signatures");
    }
    let same = input
        .left
        .iter()
        .zip(&input.right)
        .filter(|(a, b)| a == b)
        .count();
    Ok(same as f64 / input.left.len() as f64)
}
