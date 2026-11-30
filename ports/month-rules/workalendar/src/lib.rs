//! Find the nth weekday of a month.
//!
//! ```rust
//! use workalendar_weekday::{nth_weekday, Input};
//! let input: Input = serde_json::from_str(r#"{"year":2024,"month":2,"weekday":3,"n":5}"#)?;
//! let result = nth_weekday(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""2024-02-29""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub year: i32,
    pub month: u32,
    pub weekday: u32,
    pub n: u32,
}

/// Weekdays run from Monday=0 to Sunday=6. Uses calendar years 1 to 9999; a positive occurrence which does not exist returns null.
pub fn nth_weekday(input: &Input) -> Result<Option<String>, &'static str> {
    use chrono::{Datelike, NaiveDate};
    if !(1..=9999).contains(&input.year) || input.weekday > 6 || input.n == 0 {
        return Err("Invalid year, weekday or occurrence");
    }
    let first = NaiveDate::from_ymd_opt(input.year, input.month, 1).ok_or("Invalid month")?;
    if input.n > 5 {
        return Ok(None);
    }
    let day =
        1 + (7 + input.weekday - first.weekday().num_days_from_monday()) % 7 + (input.n - 1) * 7;
    Ok(first
        .with_day(day)
        .map(|date| date.format("%Y-%m-%d").to_string()))
}
