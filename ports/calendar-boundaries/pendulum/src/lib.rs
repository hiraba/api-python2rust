//! Find the first and last date of a calendar period.
//!
//! ```rust
//! use pendulum_period::{period_bounds, Input};
//! let input: Input = serde_json::from_str(r##"{"date":"2024-02-29","period":"quarter"}"##)?;
//! let result = period_bounds(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["2024-01-01","2024-03-31"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub date: String,
    pub period: String,
}

/// Handles month, quarter and year for ISO dates in years 0001–9998. Returns inclusive boundaries.
pub fn period_bounds(input: &Input) -> Result<[String; 2], &'static str> {
    use chrono::{Datelike, Months, NaiveDate};
    let date = NaiveDate::parse_from_str(&input.date, "%Y-%m-%d").map_err(|_| "invalid date")?;
    if !(1..=9998).contains(&date.year()) {
        return Err("year out of range");
    }
    let width = match input.period.as_str() {
        "month" => 1,
        "quarter" => 3,
        "year" => 12,
        _ => return Err("unknown period"),
    };
    let first = NaiveDate::from_ymd_opt(date.year(), (date.month0() / width) * width + 1, 1)
        .ok_or("invalid date")?;
    let last = first
        .checked_add_months(Months::new(width))
        .and_then(|d| d.pred_opt())
        .ok_or("date out of range")?;
    Ok([first.to_string(), last.to_string()])
}
