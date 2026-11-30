//! Compute cosine similarity of sparse feature vectors.
//!
//! ```rust
//! use gensim_cossim::{cosine, Input};
//! let input: Input = serde_json::from_str(r#"{"a":[[0,1],[4,2]],"b":[[4,2],[9,1]]}"#)?;
//! let result = cosine(&input)?;
//! assert!((result - 0.7999999999999998).abs() < 1e-9);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub a: Vec<(u32, f64)>,
    pub b: Vec<(u32, f64)>,
}

/// Each vector is a list of feature-ID and weight pairs. Repeated IDs use the last value. Empty vectors return zero. Nonempty vectors require a positive norm.
pub fn cosine(input: &Input) -> Result<f64, &'static str> {
    use std::collections::BTreeMap;
    let a: BTreeMap<_, _> = input.a.iter().copied().collect();
    let b: BTreeMap<_, _> = input.b.iter().copied().collect();
    if a.is_empty() || b.is_empty() {
        return Ok(0.0);
    }
    let norm_a = a.values().map(|x| x * x).sum::<f64>().sqrt();
    let norm_b = b.values().map(|x| x * x).sum::<f64>().sqrt();
    if norm_a == 0.0 || norm_b == 0.0 {
        return Err("Nonempty vector must have nonzero norm");
    }
    let dot = a
        .iter()
        .filter_map(|(key, v)| b.get(key).map(|w| w * v))
        .sum::<f64>();
    let value = dot / (norm_a * norm_b);
    if !value.is_finite() || !(norm_a * norm_b).is_finite() {
        return Err("Magnitude outside float64 range");
    }
    Ok(value)
}
