//! Propagate uncertainty through a linear combination.
//!
//! ```rust
//! use uncertainties_linear::{linear_combination, Input};
//! let input: Input = serde_json::from_str(r##"{"variables":[[2,3],[4,4]],"terms":[[0,1],[1,1]],"offset":0}"##)?;
//! let result = linear_combination(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[6.0,5.0]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub variables: Vec<(f64, f64)>,
    pub terms: Vec<(usize, f64)>,
    pub offset: f64,
}

/// Uses independent input variables and (index, coefficient) terms. Repeated indices share a variable, so correlated terms can cancel.
pub fn linear_combination(input: &Input) -> Result<(f64, f64), &'static str> {
    if input.variables.iter().any(|&(_, sigma)| sigma < 0.0) {
        return Err("negative standard deviation");
    }
    let mut coefficients = vec![0.0; input.variables.len()];
    let mut value = input.offset;
    for &(index, weight) in &input.terms {
        let coefficient = coefficients
            .get_mut(index)
            .ok_or("unknown variable index")?;
        *coefficient += weight;
        value += weight * input.variables[index].0;
    }
    let sigma = coefficients
        .iter()
        .zip(&input.variables)
        .fold(0.0_f64, |norm, (weight, (_, s))| norm.hypot(weight * s));
    if !value.is_finite() || !sigma.is_finite() {
        return Err("result overflow");
    }
    Ok((value, sigma))
}
