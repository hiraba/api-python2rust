//! Compute weighted sample quantiles.
//!
//! ```rust
//! use corner_sample_quantiles::{sample_quantiles, Input};
//! let input: Input = serde_json::from_str(r##"{"samples":[4,1,8],"weights":[2,1,3],"quantiles":[0,0.5,1]}"##)?;
//! let result = sample_quantiles(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[1.0,5.0,8.0]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs() <= 1e-12 * b.abs().max(1.0)));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub samples: Vec<f64>,
    pub weights: Vec<f64>,
    pub quantiles: Vec<f64>,
}

/// Interpolates sorted samples using corner's normalized cumulative weights, excluding the final weight. Positive weights are required.
pub fn sample_quantiles(input: &Input) -> Result<Vec<f64>, &'static str> {
    if input.samples.len() < 2
        || input.samples.len() != input.weights.len()
        || input.weights.iter().any(|w| *w <= 0.0)
        || input.quantiles.iter().any(|q| !(0.0..=1.0).contains(q))
    {
        return Err("invalid samples, weights or quantiles");
    }
    let mut pairs: Vec<_> = input
        .samples
        .iter()
        .copied()
        .zip(input.weights.iter().copied())
        .collect();
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut cdf = vec![0.];
    for (_, w) in &pairs[..pairs.len() - 1] {
        cdf.push(cdf.last().unwrap() + w);
    }
    let total = *cdf.last().unwrap();
    if !total.is_finite() {
        return Err("weight sum exceeds numeric range");
    }
    for x in &mut cdf {
        *x /= total;
    }
    Ok(input
        .quantiles
        .iter()
        .map(|q| {
            let i = cdf.partition_point(|x| x < q);
            if i == 0 {
                return pairs[0].0;
            }
            let t = (q - cdf[i - 1]) / (cdf[i] - cdf[i - 1]);
            pairs[i - 1].0 + (pairs[i].0 - pairs[i - 1].0) * t
        })
        .collect())
}
