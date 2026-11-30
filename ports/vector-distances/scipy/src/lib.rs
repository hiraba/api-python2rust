//! Weighted Euclidean and city-block distances between finite real vectors.
//!
//! ```rust
//! use scipy_distance::{distance, Input, Metric};
//! let request = Input { metric: Metric::Euclidean, u: vec![0., 0.], v: vec![3., 4.], w: None };
//! assert_eq!(distance(&request)?, 5.);
//! # Ok::<(), &'static str>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum Metric {
    Euclidean,
    Cityblock,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub metric: Metric,
    pub u: Vec<f64>,
    pub v: Vec<f64>,
    pub w: Option<Vec<f64>>,
}

pub fn distance(input: &Input) -> Result<f64, &'static str> {
    let n = input.u.len();
    if input.v.len() != n || input.w.as_ref().is_some_and(|w| w.len() != n) {
        return Err("Vectors and weights must have equal lengths");
    }
    let mut total = 0.0_f64;
    for i in 0..n {
        let weight = input.w.as_ref().map_or(1.0, |w| w[i]);
        if !weight.is_finite() || weight < 0.0 {
            return Err("Weights must be finite and nonnegative");
        }
        let delta = (input.u[i] - input.v[i]).abs();
        total = match input.metric {
            Metric::Cityblock => total + weight * delta,
            Metric::Euclidean => total.hypot(weight.sqrt() * delta),
        };
    }
    if !total.is_finite() {
        return Err("The result is outside the finite range");
    }
    Ok(total)
}
