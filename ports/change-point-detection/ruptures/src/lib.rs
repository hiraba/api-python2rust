//! Compute a segment's squared-error cost.
//!
//! ```rust
//! use ruptures_l2_cost::{l2_cost, Input};
//! let input: Input = serde_json::from_str(r##"{"signal":[[0,1],[1,3],[2,2]],"start":0,"end":3}"##)?;
//! let result = l2_cost(&input)?;
//! assert!((result - 4.0).abs() < 1e-10);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub signal: Vec<Vec<f64>>,
    pub start: usize,
    pub end: usize,
}

/// Computes the sum of squared deviations from each column mean over a nonempty half-open segment.
pub fn l2_cost(input: &Input) -> Result<f64, &'static str> {
    let n = input.signal.first().ok_or("empty signal")?.len();
    if n == 0
        || input.signal.iter().any(|r| r.len() != n)
        || input.start >= input.end
        || input.end > input.signal.len()
    {
        return Err("invalid segment or signal dimensions");
    }
    let rows = &input.signal[input.start..input.end];
    let mut cost = 0.0;
    for j in 0..n {
        let mean = rows.iter().map(|r| r[j]).sum::<f64>() / rows.len() as f64;
        cost += rows.iter().map(|r| (r[j] - mean).powi(2)).sum::<f64>();
    }
    if !cost.is_finite() {
        return Err("cost exceeds numeric range");
    }
    Ok(cost)
}
