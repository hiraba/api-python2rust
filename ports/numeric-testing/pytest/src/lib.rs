//! Compare finite real sequences with pytest's asymmetric expected-value tolerances.
//!
//! ```rust
//! use pytest_approx::{approx, Input};
//! let input: Input = serde_json::from_str(r###"{"expected":[1.0,2.0],"actual":[1.0000001,2.0]}"###)?;
//! let result = approx(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub struct Input {
    pub expected: Vec<f64>,
    pub actual: Vec<f64>,
    pub rel: Option<f64>,
    pub abs: Option<f64>,
}
pub fn approx(i: &Input) -> Result<bool, &'static str> {
    let rel = i.rel.unwrap_or(if i.abs.is_some() { 0.0 } else { 1e-6 });
    let abs = i.abs.unwrap_or(1e-12);
    if !rel.is_finite() || !abs.is_finite() || rel < 0.0 || abs < 0.0 {
        return Err("Tolerances must be finite and nonnegative");
    }
    Ok(i.expected.len() == i.actual.len()
        && i.expected
            .iter()
            .zip(&i.actual)
            .all(|(&e, &a)| e == a || (e - a).abs() <= abs.max(rel * e.abs())))
}
