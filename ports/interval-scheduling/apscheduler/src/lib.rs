//! Compute the next interval trigger time.
//!
//! ```rust
//! use apscheduler_interval::{next_fire, Input};
//! let input: Input = serde_json::from_str(r##"{"start":100,"now":135,"interval":10}"##)?;
//! let result = next_fire(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"140"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub start: i64,
    pub now: i64,
    pub interval: u32,
    pub previous: Option<i64>,
    pub end: Option<i64>,
}

/// Uses whole UTC Unix seconds between 1970 and 2099 with a positive interval, optional previous fire time and inclusive end. Jitter is disabled.
pub fn next_fire(input: &Input) -> Result<Option<i64>, &'static str> {
    let supported = 0..4_102_444_800i64;
    if input.interval == 0
        || [
            Some(input.start),
            Some(input.now),
            input.previous,
            input.end,
        ]
        .into_iter()
        .flatten()
        .any(|v| !supported.contains(&v))
    {
        return Err("invalid timestamp or interval");
    }
    let step = i64::from(input.interval);
    let next = if let Some(last) = input.previous {
        last + step
    } else {
        let elapsed = (input.now - input.start).max(0);
        input.start + ((elapsed + step - 1) / step) * step
    };
    Ok(Some(next).filter(|t| input.end.is_none_or(|end| *t <= end)))
}
