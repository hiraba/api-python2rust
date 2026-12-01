//! Parse textual rate limits and their durations.
//!
//! ```rust
//! use limits_rate_spec::{rate_spec, Input};
//! let input: Input = serde_json::from_str(r##"{"limits":"2/minute; 3 per 2 hours"}"##)?;
//! let result = rate_spec(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[[2,1,"minute",60],[3,2,"hour",7200]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub limits: String,
}

/// Accepts one or more positive quotas using / or per and second, minute, hour or day units, separated by semicolons.
pub fn rate_spec(input: &Input) -> Result<Vec<(u64, u64, String, u64)>, &'static str> {
    use std::sync::LazyLock;
    static RATE: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(
            r"(?i)^\s*([0-9]+)\s*(?:/|per)\s*(?:([0-9]+)\s*)?(second|minute|hour|day)s?\s*$",
        )
        .unwrap()
    });
    let mut result = Vec::new();
    for r in input.limits.split(';') {
        let m = RATE.captures(r).ok_or("invalid rate")?;
        let n = m[1].parse().map_err(|_| "quota overflow")?;
        let times = m
            .get(2)
            .map_or("1", |v| v.as_str())
            .parse::<u64>()
            .map_err(|_| "duration overflow")?;
        if n == 0 || times == 0 {
            return Err("expected positive rate");
        }
        let unit = m[3].to_ascii_lowercase();
        let seconds = match unit.as_str() {
            "second" => 1,
            "minute" => 60,
            "hour" => 3600,
            _ => 86400,
        };
        result.push((
            n,
            times,
            unit,
            times.checked_mul(seconds).ok_or("duration overflow")?,
        ));
    }
    Ok(result)
}
