//! Encode signed durations for iCalendar.
//!
//! ```rust
//! use icalendar_duration::{duration, Input};
//! let input: Input = serde_json::from_str(r#"{"seconds":-90061}"#)?;
//! let result = duration(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""-P1DT1H1M1S""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub seconds: i64,
}

/// Encodes whole seconds with day, hour, minute and second components. Supports the range of Python timedelta with whole seconds.
pub fn duration(input: &Input) -> Result<String, &'static str> {
    use std::fmt::Write;
    if !(-86_399_999_913_600..=86_399_999_999_999).contains(&input.seconds) {
        return Err("Duration outside timedelta range");
    }
    if input.seconds == 0 {
        return Ok("P0D".into());
    }
    let n = input.seconds.unsigned_abs();
    let days = n / 86400;
    let hours = n / 3600 % 24;
    let minutes = n / 60 % 60;
    let seconds = n % 60;
    let mut out = if input.seconds < 0 { "-P" } else { "P" }.to_owned();
    if days > 0 {
        write!(out, "{days}D").unwrap();
    }
    if hours + minutes + seconds > 0 {
        out.push('T');
    }
    for (value, suffix) in [(hours, 'H'), (minutes, 'M'), (seconds, 'S')] {
        if value > 0 {
            write!(out, "{value}{suffix}").unwrap();
        }
    }
    Ok(out)
}
