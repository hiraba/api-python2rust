//! Estimate a Kaplan–Meier survival curve.
//!
//! ```rust
//! use lifelines_km::{survival_curve, Input};
//! let input: Input = serde_json::from_str(r##"{"observations":[[1,true],[1,false],[2,true],[3,false]]}"##)?;
//! let result = survival_curve(&input)?;
//! let expected: Vec<(u32,f64)> = serde_json::from_str(r##"[[0,1.0],[1,0.7500000000000001],[2,0.37500000000000006],[3,0.37500000000000006]]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(&(t,a),(u,b))| t==u && (a-b).abs()<1e-12));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub observations: Vec<(u32, bool)>,
}

/// Accepts nonnegative integer durations and event flags without delayed entry. Returns (time, survival probability) pairs, including censored times and the baseline.
pub fn survival_curve(input: &Input) -> Result<Vec<(u32, f64)>, &'static str> {
    use std::collections::BTreeMap;
    let mut counts = BTreeMap::new();
    if input.observations.is_empty() {
        return Err("expected observations");
    }
    for &(time, event) in &input.observations {
        let entry = counts.entry(time).or_insert((0usize, 0usize));
        entry.0 += 1;
        entry.1 += usize::from(event);
    }
    let mut curve = Vec::new();
    if !counts.contains_key(&0) {
        curve.push((0, 1.0));
    }
    let mut at_risk = input.observations.len();
    let mut survival = 1.0;
    for (time, (removed, events)) in counts {
        survival *= (at_risk - events) as f64 / at_risk as f64;
        curve.push((time, survival));
        at_risk -= removed;
    }
    Ok(curve)
}
