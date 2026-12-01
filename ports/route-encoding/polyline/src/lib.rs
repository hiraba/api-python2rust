//! Encode a geographic route as a polyline.
//!
//! ```rust
//! use polyline_encode::{encode_route, Input};
//! let input: Input = serde_json::from_str(r##"{"points":[[38.5,-120.2],[40.7,-120.95],[43.252,-126.453]],"precision":5}"##)?;
//! let result = encode_route(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""_p~iF~ps|U_ulLnnqC_mqNvxq`@""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub points: Vec<[f64; 2]>,
    pub precision: u8,
}

/// Encodes ordered (latitude, longitude) pairs with precision 0–8, rounding half away from zero and encoding coordinate deltas.
pub fn encode_route(input: &Input) -> Result<String, &'static str> {
    if input.precision > 8 {
        return Err("precision must be 0 through 8");
    }
    let factor = 10.0_f64.powi(i32::from(input.precision));
    let mut last = [0i64; 2];
    let mut encoded = String::new();
    for &[lat, lon] in &input.points {
        if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
            return Err("coordinates outside Earth bounds");
        }
        for (previous, coordinate) in last.iter_mut().zip([lat, lon]) {
            let scaled = coordinate * factor;
            let rounded = (scaled.abs() + 0.5).floor().copysign(scaled) as i64;
            let delta = rounded - *previous;
            *previous = rounded;
            let mut bits = ((delta as u64) << 1) ^ ((delta >> 63) as u64);
            while bits >= 32 {
                encoded.push(char::from(((bits & 31) as u8 | 32) + 63));
                bits >>= 5;
            }
            encoded.push(char::from(bits as u8 + 63));
        }
    }
    Ok(encoded)
}
