//! Offset a date by working days.
//!
//! ```rust
//! use holidays_working_day::{working_day, Input};
//! let input: Input = serde_json::from_str(r##"{"date":"2025-05-02","offset":1,"holidays":["2025-05-05"]}"##)?;
//! let result = working_day(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""2025-05-06""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn parse_date(s: &str) -> Result<chrono::NaiveDate, &'static str> {
    use chrono::Datelike;
    chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .ok()
        .filter(|d| (1..=9999).contains(&d.year()))
        .ok_or("invalid calendar date")
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub date: String,
    pub offset: i32,
    pub holidays: Vec<String>,
}

/// Uses a supplied set of holidays and a Saturday/Sunday weekend. Accepts offsets from −3660 to 3660 and four-digit positive calendar years.
pub fn working_day(input: &Input) -> Result<String, &'static str> {
    use chrono::{Datelike, Days, Weekday};
    let mut date = parse_date(&input.date)?;
    let holidays = input
        .holidays
        .iter()
        .map(|s| parse_date(s))
        .collect::<Result<std::collections::HashSet<_>, _>>()?;
    if input.offset.unsigned_abs() > 3660 {
        return Err("offset exceeds 3660 days");
    }
    let working = |d: chrono::NaiveDate| {
        !matches!(d.weekday(), Weekday::Sat | Weekday::Sun) && !holidays.contains(&d)
    };
    let mut remaining = input.offset.unsigned_abs();
    while remaining > 0 || (input.offset == 0 && !working(date)) {
        date = if input.offset < 0 {
            date.checked_sub_days(Days::new(1))
        } else {
            date.checked_add_days(Days::new(1))
        }
        .filter(|d| (1..=9999).contains(&d.year()))
        .ok_or("calendar range exceeded")?;
        if working(date) {
            remaining = remaining.saturating_sub(1);
        }
    }
    Ok(date.to_string())
}
