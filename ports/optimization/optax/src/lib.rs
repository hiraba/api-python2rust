//! Compute a sequence of scalar Adam updates.
//!
//! ```rust
//! use optax_adam_updates::{adam_updates, Input};
//! let input: Input = serde_json::from_str(r##"{"gradients":[2,0,-1],"learning_rate":0.01}"##)?;
//! let result = adam_updates(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[-0.009999999950000001,-0.006700582493973258,-0.001772671967098127]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs()<1e-12));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub gradients: Vec<f64>,
    pub learning_rate: f64,
}

/// Uses beta1=0.9, beta2=0.999, epsilon=1e-8 and bias correction with the specified learning rate.
pub fn adam_updates(input: &Input) -> Result<Vec<f64>, &'static str> {
    let (mut m, mut v) = (0.0, 0.0);
    let mut result = Vec::new();
    for (i, &g) in input.gradients.iter().enumerate() {
        m = 0.9 * m + (1.0 - 0.9) * g;
        v = 0.999 * v + (1.0 - 0.999) * g * g;
        let t = (i + 1) as f64;
        let step = -input.learning_rate * (m / (1.0 - 0.9_f64.powf(t)))
            / ((v / (1.0 - 0.999_f64.powf(t))).sqrt() + 1e-8);
        if !step.is_finite() || !v.is_finite() {
            return Err("update exceeds numeric range");
        }
        result.push(step);
    }
    Ok(result)
}
