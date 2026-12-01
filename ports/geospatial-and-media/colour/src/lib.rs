//! Convert normalized RGB to HSL.
//!
//! ```rust
//! use colour_rgb_hsl::{rgb_hsl, Input};
//! let input: Input = serde_json::from_str(r##"{"rgb":[0.2,0.6,0.4]}"##)?;
//! let result = rgb_hsl(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[0.41666666666666663,0.49999999999999994,0.4]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs() <= 1e-12 * b.abs().max(1.0)));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub rgb: [f64; 3],
}

/// Returns hue in turns, saturation and lightness in [0,1].
pub fn rgb_hsl(input: &Input) -> Result<Vec<f64>, &'static str> {
    let [r, g, b] = input.rgb;
    if input.rgb.iter().any(|v| !(0.0..=1.0).contains(v)) {
        return Err("RGB channels must be in [0,1]");
    }
    let hi = r.max(g).max(b);
    let lo = r.min(g).min(b);
    let d = hi - lo;
    let l = (hi + lo) / 2.0;
    if d < 0.0000005 {
        return Ok(vec![0., 0., l]);
    }
    let s = if l < 0.5 {
        d / (hi + lo)
    } else {
        d / (2. - hi - lo)
    };
    let h = if r == hi {
        (g - b) / d
    } else if g == hi {
        (b - r) / d + 2.
    } else {
        (r - g) / d + 4.
    };
    Ok(vec![(h / 6.).rem_euclid(1.), s, l])
}
