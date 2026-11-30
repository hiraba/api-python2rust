//! Accumulate cumulative histogram bucket counts.
//!
//! ```rust
//! use prometheus_histogram::{bucket_counts, Input};
//! let input: Input = serde_json::from_str(r#"{"bounds":[1,5],"observations":[0,1,2,8]}"#)?;
//! let result = bucket_counts(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#"[2,3,4]"#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub bounds: Vec<f64>,
    pub observations: Vec<f64>,
}

/// Supply strictly increasing finite upper bounds. Counts include the implicit +Inf bucket as the final element. Observations are finite JSON numbers.
pub fn bucket_counts(input: &Input) -> Result<Vec<usize>, &'static str> {
    if input.bounds.is_empty() || input.bounds.windows(2).any(|w| w[0] >= w[1]) {
        return Err("Supply one or more strictly increasing bounds");
    }
    let mut counts = vec![0; input.bounds.len() + 1];
    for value in &input.observations {
        counts[input.bounds.partition_point(|limit| limit < value)] += 1;
    }
    for idx in 1..counts.len() {
        counts[idx] += counts[idx - 1];
    }
    Ok(counts)
}
