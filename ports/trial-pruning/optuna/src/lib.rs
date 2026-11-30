//! Apply the median stopping rule to trial histories.
//!
//! ```rust
//! use optuna_median::{should_prune, Input};
//! let input: Input = serde_json::from_str(r#"{"completed":[[2,3],[5,5]],"current":[6,7],"startup":2,"maximize":false}"#)?;
//! let result = should_prune(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"true"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub completed: Vec<Vec<f64>>,
    pub current: Vec<f64>,
    pub startup: usize,
    pub maximize: bool,
}

/// Dense finite per-step observations for one objective. Checks every step with zero warmup and the requested completed-trial startup threshold.
pub fn should_prune(input: &Input) -> Result<bool, &'static str> {
    if input.current.is_empty() || input.completed.len() < input.startup {
        return Ok(false);
    }
    let step = input.current.len() - 1;
    let mut prior: Vec<f64> = input
        .completed
        .iter()
        .filter_map(|v| v.get(step).copied())
        .collect();
    if prior.is_empty() {
        return Ok(false);
    }
    prior.sort_by(f64::total_cmp);
    let mid = prior.len() / 2;
    let median = if prior.len().is_multiple_of(2) {
        prior[mid - 1].midpoint(prior[mid])
    } else {
        prior[mid]
    };
    let best = if input.maximize {
        input
            .current
            .iter()
            .copied()
            .fold(f64::NEG_INFINITY, f64::max)
    } else {
        input.current.iter().copied().fold(f64::INFINITY, f64::min)
    };
    Ok(if input.maximize {
        best < median
    } else {
        best > median
    })
}
