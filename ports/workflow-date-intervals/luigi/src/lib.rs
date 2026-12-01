//! Resolve a workflow date to its ISO week interval.
//!
//! ```rust
//! use luigi_iso_week::{week_interval, Input};
//! let input: Input = serde_json::from_str(r##"{"date":"2021-01-01"}"##)?;
//! let result = week_interval(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["2020-W53","2020-12-28","2021-01-04"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub date: String,
}

/// Returns Luigi’s week identifier, inclusive start date and exclusive end date for an ISO date in years 0002–9998.
pub fn week_interval(input: &Input) -> Result<[String; 3], &'static str> {
    use chrono::{Datelike, Days, NaiveDate};
    let d =
        NaiveDate::parse_from_str(&input.date, "%Y-%m-%d").map_err(|_| "invalid calendar date")?;
    if !(2..=9998).contains(&d.year()) {
        return Err("date outside supported years");
    }
    let week = d.iso_week();
    let start = d - Days::new(u64::from(d.weekday().num_days_from_monday()));
    let end = start + Days::new(7);
    Ok([
        format!("{}-W{:02}", week.year(), week.week()),
        start.to_string(),
        end.to_string(),
    ])
}
