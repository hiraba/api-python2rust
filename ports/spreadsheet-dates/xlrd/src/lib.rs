//! Convert an Excel serial date to a timestamp.
//!
//! ```rust
//! use xlrd_serial_date::{serial_date, Input};
//! let input: Input = serde_json::from_str(r##"{"serial":61.5,"datemode":0}"##)?;
//! let result = serial_date(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""1900-03-01T12:00:00.000""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub serial: f64,
    pub datemode: u8,
}

/// Accepts nonnegative serials through year 9999 in either Excel date system, with millisecond resolution.
pub fn serial_date(input: &Input) -> Result<String, &'static str> {
    use chrono::{Duration, NaiveDate};
    if !input.serial.is_finite() || !(0.0..2958466.0).contains(&input.serial) || input.datemode > 1
    {
        return Err("invalid serial date or datemode");
    }
    let base = match (input.datemode, input.serial < 60.0) {
        (1, _) => (1904, 1, 1),
        (_, true) => (1899, 12, 31),
        _ => (1899, 12, 30),
    };
    let days = input.serial.floor();
    let ms = ((input.serial - days) * 86400000.0).round_ties_even() as i64;
    let date = NaiveDate::from_ymd_opt(base.0, base.1, base.2)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        + Duration::days(days as i64)
        + Duration::milliseconds(ms);
    use chrono::Datelike;
    if date.year() > 9999 {
        return Err("year out of range");
    }
    Ok(date.format("%Y-%m-%dT%H:%M:%S%.3f").to_string())
}
