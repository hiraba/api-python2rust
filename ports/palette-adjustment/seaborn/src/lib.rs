//! Desaturate RGB colors at constant HSL lightness.
//!
//! ```rust
//! use seaborn_desaturate::{desaturate, Input};
//! let input: Input = serde_json::from_str(r#"{"rgb":[0.8,0.2,0.4],"proportion":0.5}"#)?;
//! let result = desaturate(&input)?;
//! for (value, expected) in result.iter().zip([0.65, 0.35, 0.45]) {
//!     assert!((value - expected).abs() < 1e-12);
//! }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub rgb: [f64; 3],
    pub proportion: f64,
}

/// Accepts normalized RGB triples and a saturation multiplier from 0 to 1.
pub fn desaturate(input: &Input) -> Result<[f64; 3], &'static str> {
    if !input
        .rgb
        .iter()
        .chain([&input.proportion])
        .all(|v| (0.0..=1.0).contains(v))
    {
        return Err("RGB and proportion must be in [0, 1]");
    }
    let [r, g, b] = input.rgb;
    let midpoint = (r.max(g).max(b) + r.min(g).min(b)) / 2.0;
    Ok(input
        .rgb
        .map(|v| midpoint + (v - midpoint) * input.proportion))
}
