//! Match a clock minute against a five-field cron schedule.
//!
//! ```rust
//! use croniter_match::{matches, Input};
//! let input: Input = serde_json::from_str(r#"{"schedule":"*/15 9 * * 1,2,3,4,5","time":"2024-06-03 09:30"}"#)?;
//! let result = matches(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"true"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn field(
    text: &str,
    lo: usize,
    hi: usize,
    steps: bool,
    sunday: bool,
) -> Result<[bool; 60], &'static str> {
    let mut values = [false; 60];
    if text == "*" {
        values[lo..=hi].fill(true);
    } else if let Some(step) = text.strip_prefix("*/").filter(|_| steps) {
        let n = step.parse::<usize>().map_err(|_| "Invalid step")?;
        if n == 0 {
            return Err("Expected positive step");
        }
        for i in (lo..=hi).step_by(n) {
            values[i] = true;
        }
    } else {
        for token in text.split(',') {
            if !token.bytes().all(|b| b.is_ascii_digit()) {
                return Err("Unsupported cron field");
            }
            let n = token.parse::<usize>().map_err(|_| "Invalid number")?;
            if !(lo..=hi).contains(&n) {
                return Err("Value outside cron field range");
            }
            values[n] = true;
        }
    }
    if sunday && values[7] {
        values[0] = true;
    }
    Ok(values)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub schedule: String,
    pub time: String,
}

/// Uses naive YYYY-MM-DD HH:MM timestamps. Fields support *, single integers and comma lists; minutes and hours also allow */step. Weekdays use Sunday=0 or 7. Restricted day fields use OR.
pub fn matches(input: &Input) -> Result<bool, &'static str> {
    use chrono::{Datelike, NaiveDateTime, Timelike};
    let time = NaiveDateTime::parse_from_str(&input.time, "%Y-%m-%d %H:%M")
        .map_err(|_| "Expected YYYY-MM-DD HH:MM")?;
    if !(1..=9999).contains(&time.year()) {
        return Err("Expected calendar year 0001 through 9999");
    }
    let fields: Vec<_> = input.schedule.split_whitespace().collect();
    if fields.len() != 5 {
        return Err("Expected five fields");
    }
    let minute = field(fields[0], 0, 59, true, false)?;
    let hour = field(fields[1], 0, 23, true, false)?;
    let day = field(fields[2], 1, 31, false, false)?;
    let month = field(fields[3], 1, 12, false, false)?;
    let weekday = field(fields[4], 0, 7, false, true)?;
    let dw = weekday[time.weekday().num_days_from_sunday() as usize];
    let dm = day[time.day() as usize];
    let days = if day[1..=31].iter().all(|x| *x) || weekday[..7].iter().all(|x| *x) {
        dm && dw
    } else {
        dm || dw
    };
    Ok(minute[time.minute() as usize]
        && hour[time.hour() as usize]
        && month[time.month() as usize]
        && days)
}
