//! Determine the UTM zone and latitude band.
//!
//! ```rust
//! use utm_zone::{zone, Input};
//! let input: Input = serde_json::from_str(r##"{"latitude":78,"longitude":20}"##)?;
//! let result = zone(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[33,"X"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub latitude: f64,
    pub longitude: f64,
}

/// Accepts latitudes from 80°S through 84°N, wraps longitude and applies the Norway and Svalbard exceptions.
pub fn zone(input: &Input) -> Result<(u8, char), &'static str> {
    let lat = input.latitude;
    if !(-80.0..=84.0).contains(&lat) {
        return Err("outside UTM latitude range");
    }
    let lon = ((input.longitude % 360.0) + 540.0) % 360.0 - 180.0;
    let zone = if (56.0..64.0).contains(&lat) && (3.0..12.0).contains(&lon) {
        32
    } else if (72.0..=84.0).contains(&lat) && (0.0..42.0).contains(&lon) {
        if lon < 9.0 {
            31
        } else if lon < 21.0 {
            33
        } else if lon < 33.0 {
            35
        } else {
            37
        }
    } else {
        ((lon + 180.0) / 6.0) as u8 + 1
    };
    let bands = b"CDEFGHJKLMNPQRSTUVWXX";
    Ok((zone, bands[((lat + 80.0) / 8.0) as usize] as char))
}
