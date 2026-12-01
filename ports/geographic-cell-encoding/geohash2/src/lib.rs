//! Encode geographic cells and recover their bounds.
//!
//! ```rust
//! use geohash2_cell::{geohash_cell, Input};
//! let input: Input = serde_json::from_str(r##"{"latitude":35.68,"longitude":139.76,"precision":6}"##)?;
//! let result = geohash_cell(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["xn76ur",35.68084716796875,139.7625732421875,0.00274658203125,0.0054931640625]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub latitude: f64,
    pub longitude: f64,
    pub precision: u8,
}

/// Uses latitude/longitude in degrees and precision 1–12. Returns the hash, center latitude/longitude and both half-widths in degrees.
pub fn geohash_cell(input: &Input) -> Result<(String, f64, f64, f64, f64), &'static str> {
    if !(-90.0..=90.0).contains(&input.latitude)
        || !(-180.0..=180.0).contains(&input.longitude)
        || !(1..=12).contains(&input.precision)
    {
        return Err("coordinate or precision outside range");
    }
    let mut lat = [-90.0, 90.0];
    let mut lon = [-180.0, 180.0];
    const DIGITS: &[u8; 32] = b"0123456789bcdefghjkmnpqrstuvwxyz";
    let mut hash = String::new();
    let mut index = 0;
    for i in 0..input.precision * 5 {
        let (bounds, value) = if i % 2 == 0 {
            (&mut lon, input.longitude)
        } else {
            (&mut lat, input.latitude)
        };
        let middle = (bounds[0] + bounds[1]) / 2.0;
        let upper = value > middle;
        bounds[usize::from(!upper)] = middle;
        index = (index << 1) | usize::from(upper);
        if i % 5 == 4 {
            hash.push(char::from(DIGITS[index]));
            index = 0;
        }
    }
    Ok((
        hash,
        (lat[0] + lat[1]) / 2.0,
        (lon[0] + lon[1]) / 2.0,
        (lat[1] - lat[0]) / 2.0,
        (lon[1] - lon[0]) / 2.0,
    ))
}
