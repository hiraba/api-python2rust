//! Apply year and month offsets, clamp to month end, then apply the day offset.
//!
//! ```rust
//! use dateutil_shift::{shift_date, Input};
//! let input: Input = serde_json::from_str(r###"{"date":"2024-01-31","months":1}"###)?;
//! let result = shift_date(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use chrono::{Datelike, Duration, NaiveDate};
use serde::Deserialize;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub date: String,
    #[serde(default)]
    pub years: i32,
    #[serde(default)]
    pub months: i32,
    #[serde(default)]
    pub days: i32,
}
pub fn shift_date(i: &Input) -> Result<String, &'static str> {
    let date = NaiveDate::parse_from_str(&i.date, "%Y-%m-%d").map_err(|_| "Expected ISO date")?;
    let month = (i64::from(date.year()) + i64::from(i.years)) * 12
        + i64::from(date.month0())
        + i64::from(i.months);
    let year = i32::try_from(month.div_euclid(12)).map_err(|_| "Date out of range")?;
    if !(1..=9999).contains(&year) {
        return Err("Date out of range");
    }
    let m = month.rem_euclid(12) as u32 + 1;
    let adjusted = (1..=date.day())
        .rev()
        .find_map(|d| NaiveDate::from_ymd_opt(year, m, d))
        .ok_or("Invalid date")?;
    let final_date = adjusted
        .checked_add_signed(Duration::days(i64::from(i.days)))
        .ok_or("Date out of range")?;
    if !(1..=9999).contains(&final_date.year()) {
        return Err("Date out of range");
    }
    Ok(final_date.to_string())
}
