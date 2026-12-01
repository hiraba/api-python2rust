//! Score a categorical hidden Markov model.
//!
//! ```rust
//! use hmmlearn_log_likelihood::{log_likelihood, Input};
//! let input: Input = serde_json::from_str(r##"{"start":[0.6,0.4],"transition":[[0.7,0.3],[0.4,0.6]],"emission":[[0.8,0.2],[0.1,0.9]],"observations":[0,1,1]}"##)?;
//! let result = log_likelihood(&input)?;
//! assert!((result - -2.098763004754089).abs() < 1e-10);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub start: Vec<f64>,
    pub transition: Vec<Vec<f64>>,
    pub emission: Vec<Vec<f64>>,
    pub observations: Vec<usize>,
}

/// Uses scaled forward recursion on normalized start, transition and emission probabilities for a nonempty observation sequence of positive likelihood.
pub fn log_likelihood(input: &Input) -> Result<f64, &'static str> {
    let n = input.start.len();
    let symbols = input.emission.first().map_or(0, Vec::len);
    let valid = |r: &[f64], len| {
        r.len() == len && r.iter().all(|v| *v >= 0.0) && (r.iter().sum::<f64>() - 1.0).abs() < 1e-10
    };
    if !valid(&input.start, n)
        || input.transition.len() != n
        || input.emission.len() != n
        || !input.transition.iter().all(|r| valid(r, n))
        || !input.emission.iter().all(|r| valid(r, symbols))
        || input.observations.is_empty()
    {
        return Err("invalid probability tables or empty sequence");
    }
    let mut state = input.start.clone();
    let mut score = 0.0;
    for (t, &symbol) in input.observations.iter().enumerate() {
        if symbol >= symbols {
            return Err("unknown symbol");
        }
        if t > 0 {
            state = (0..n)
                .map(|j| {
                    state
                        .iter()
                        .enumerate()
                        .map(|(i, v)| v * input.transition[i][j])
                        .sum()
                })
                .collect();
        }
        for (i, v) in state.iter_mut().enumerate() {
            *v *= input.emission[i][symbol];
        }
        let norm = state.iter().sum::<f64>();
        if norm <= 0.0 {
            return Err("zero sequence likelihood");
        }
        score += norm.ln();
        for v in &mut state {
            *v /= norm;
        }
    }
    Ok(score)
}
