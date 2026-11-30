//! A single real-valued Haar decomposition with explicit right boundary extension.
//!
//! ```rust
//! use pywavelets_haar::{dwt, Input};
//! let input: Input = serde_json::from_str(r###"{"signal":[1,2,3,4,5],"mode":"symmetric"}"###)?;
//! let result = dwt(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::{Deserialize, Serialize};
#[derive(Deserialize, Clone, Copy, Default)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Symmetric,
    Periodization,
    Periodic,
    Zero,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub signal: Vec<f64>,
    #[serde(default)]
    pub mode: Mode,
}
#[derive(Serialize)]
pub struct Coefficients {
    pub approximation: Vec<f64>,
    pub detail: Vec<f64>,
}
pub fn dwt(i: &Input) -> Result<Coefficients, &'static str> {
    let first = *i.signal.first().ok_or("Expected a nonempty signal")?;
    let mut a = Vec::new();
    let mut d = Vec::new();
    for pair in i.signal.chunks(2) {
        let x = pair[0];
        let y = pair.get(1).copied().unwrap_or(match i.mode {
            Mode::Symmetric | Mode::Periodization => x,
            Mode::Periodic => first,
            Mode::Zero => 0.0,
        });
        let lo = x * std::f64::consts::FRAC_1_SQRT_2;
        let hi = y * std::f64::consts::FRAC_1_SQRT_2;
        if !(lo + hi).is_finite() || !(lo - hi).is_finite() {
            return Err("Nonfinite coefficient");
        }
        a.push(lo + hi);
        d.push(lo - hi)
    }
    Ok(Coefficients {
        approximation: a,
        detail: d,
    })
}
