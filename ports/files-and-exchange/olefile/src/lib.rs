//! Convert OLE FILETIME timestamps.
//!
//! ```rust
//! use olefile_filetime::{filetime, Input};
//! let input: Input = serde_json::from_str(r##"{"ticks":"116444736001234569"}"##)?;
//! let result = filetime(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""1970-01-01T00:00:00.123456""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub ticks: String,
}

/// Takes unsigned decimal 100-nanosecond ticks since 1601 and returns an ISO timestamp truncated to microseconds through year 9999.
pub fn filetime(input: &Input) -> Result<String, &'static str> {
    let ticks = input.ticks.parse::<u64>().map_err(|_| "invalid FILETIME")?;
    let micros = (ticks / 10) as i64 - 11644473600000000i64;
    let dt = chrono::DateTime::from_timestamp_micros(micros).ok_or("invalid timestamp")?;
    use chrono::Datelike;
    if dt.year() > 9999 {
        return Err("year exceeds 9999");
    }
    Ok(dt.format("%Y-%m-%dT%H:%M:%S%.6f").to_string())
}
