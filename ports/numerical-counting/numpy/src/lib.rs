//! The one-dimensional integer and floating-weight forms of NumPy's bincount.
//!
//! ```rust
//! use numpy_bincount::{bincount, Counts, Input};
//! let input = Input { x: vec![1, 0, 1], weights: None, minlength: 4 };
//! let Counts::Integers(counts) = bincount(&input)? else { unreachable!() };
//! assert_eq!(counts, [1, 2, 0, 0]);
//! # Ok::<(), &'static str>(())
//! ```
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub x: Vec<usize>,
    pub weights: Option<Vec<f64>>,
    #[serde(default)]
    pub minlength: usize,
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum Counts {
    Integers(Vec<u64>),
    Weighted(Vec<f64>),
}

pub fn bincount(input: &Input) -> Result<Counts, &'static str> {
    let bins = input
        .x
        .iter()
        .max()
        .map_or(0, |i| i.saturating_add(1))
        .max(input.minlength);
    if bins > 100_000 {
        return Err("Output exceeds 100,000 bins");
    }
    if input.x.is_empty() {
        return Ok(Counts::Integers(vec![0; bins]));
    }
    if let Some(weights) = &input.weights {
        if weights.len() != input.x.len() {
            return Err("Each index needs one weight");
        }
        let mut counts = vec![0.0; bins];
        for (&i, &weight) in input.x.iter().zip(weights) {
            counts[i] += weight;
            if !counts[i].is_finite() {
                return Err("Weighted count exceeds the finite range");
            }
        }
        return Ok(Counts::Weighted(counts));
    }
    let mut counts = vec![0; bins];
    for &i in &input.x {
        counts[i] += 1;
    }
    Ok(Counts::Integers(counts))
}
