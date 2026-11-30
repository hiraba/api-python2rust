//! Find the first and last dates of a calendar period.
//!
//! ```rust
//! use arrow_span::{span, Input};
//! let input: Input = serde_json::from_str(r#"{"date":"2024-02-29","frame":"quarter"}"#)?;
//! let result = span(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#"["2024-01-01","2024-03-31"]"#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Frame {
    Week,
    Month,
    Quarter,
    Year,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub date: String,
    pub frame: Frame,
}

/// UTC dates in years 0001–9998. Returns inclusive calendar dates for a week (Monday start), month, quarter or year.
pub fn span(input: &Input) -> Result<[String; 2], &'static str> {
    use chrono::{Datelike, Duration, Months, NaiveDate};
    let date = NaiveDate::parse_from_str(&input.date, "%Y-%m-%d").map_err(|_| "Invalid date")?;
    if !(1..=9998).contains(&date.year()) {
        return Err("Expected year 0001 through 9998");
    }
    let (start, end) = match input.frame {
        Frame::Week => {
            let monday = date - Duration::days(i64::from(date.weekday().num_days_from_monday()));
            (monday, monday + Duration::days(6))
        }
        _ => {
            let width = match input.frame {
                Frame::Quarter => 3,
                Frame::Year => 12,
                _ => 1,
            };
            let month = 1 + (date.month0() / width) * width;
            let first = date.with_day(1).unwrap().with_month(month).unwrap();
            (first, (first + Months::new(width)).pred_opt().unwrap())
        }
    };
    Ok([start.to_string(), end.to_string()])
}
