//! Convert a UTC instant to a local clock and offset.
//!
//! ```rust
//! use pytz_local_clock::{local_time, Input};
//! let input: Input = serde_json::from_str(r#"{"unix_seconds":1710054000,"zone":"America/New_York"}"#)?;
//! let result = local_time(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""2024-03-10T03:00:00-04:00""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub unix_seconds: i64,
    pub zone: String,
}

/// Uses UTC Unix seconds in 2000–2037 for UTC, Asia/Tokyo, America/New_York, Europe/London and Australia/Sydney. Returns local ISO time with offset across daylight-saving transitions.
pub fn local_time(input: &Input) -> Result<String, &'static str> {
    use chrono::{DateTime, Datelike, Utc};
    let utc = DateTime::<Utc>::from_timestamp(input.unix_seconds, 0)
        .filter(|dt| (2000..=2037).contains(&dt.year()))
        .ok_or("Expected UTC year 2000 through 2037")?;
    if !matches!(
        input.zone.as_str(),
        "UTC" | "Asia/Tokyo" | "America/New_York" | "Europe/London" | "Australia/Sydney"
    ) {
        return Err("Unsupported time zone");
    }
    let zone = input
        .zone
        .parse::<chrono_tz::Tz>()
        .map_err(|_| "Unknown time zone")?;
    Ok(utc
        .with_timezone(&zone)
        .to_rfc3339_opts(chrono::SecondsFormat::Secs, false))
}
