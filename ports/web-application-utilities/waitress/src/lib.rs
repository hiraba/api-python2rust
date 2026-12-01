//! Format HTTP dates.
//!
//! ```rust
//! use waitress_http_date::{http_date, Input};
//! let input: Input = serde_json::from_str(r##"{"seconds":946684800}"##)?;
//! let result = http_date(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""Sat, 01 Jan 2000 00:00:00 GMT""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub seconds: i64,
}

/// Formats whole Unix seconds from 1970 through year 9999 as an English GMT date.
pub fn http_date(input: &Input) -> Result<String, &'static str> {
    if !(0..=253402300799).contains(&input.seconds) {
        return Err("timestamp outside supported range");
    }
    let d = chrono::DateTime::from_timestamp(input.seconds, 0).ok_or("invalid timestamp")?;
    Ok(d.format("%a, %d %b %Y %H:%M:%S GMT").to_string())
}
