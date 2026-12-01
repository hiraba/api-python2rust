//! Add business days to a date.
//!
//! ```rust
//! use business_calendar_business_offset::{business_offset, Input};
//! let input: Input = serde_json::from_str(r##"{"date":"2024-02-29","holidays":["2024-03-01"],"offset":1}"##)?;
//! let result = business_offset(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""2024-03-04""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub date: String,
    pub holidays: Vec<String>,
    pub offset: i32,
}

/// Monday to Friday are workdays. Supply ISO dates for additional holidays and a signed offset of up to 10,000 working days.
pub fn business_offset(input: &Input) -> Result<String, &'static str> {
    use chrono::{Datelike, NaiveDate};
    let parse = |s: &str| NaiveDate::parse_from_str(s, "%Y-%m-%d").map_err(|_| "invalid date");
    let mut d = parse(&input.date)?;
    let holidays = input
        .holidays
        .iter()
        .map(|s| parse(s))
        .collect::<Result<std::collections::HashSet<_>, _>>()?;
    let mut n = input.offset.unsigned_abs();
    if n > 10000 {
        return Err("offset exceeds 10000 days");
    }
    while n > 0 {
        d = if input.offset > 0 {
            d.succ_opt()
        } else {
            d.pred_opt()
        }
        .ok_or("date overflow")?;
        if d.weekday().num_days_from_monday() < 5 && !holidays.contains(&d) {
            n -= 1;
        }
    }
    if !(1..=9999).contains(&d.year()) {
        return Err("result outside ISO date range");
    }
    Ok(d.to_string())
}
