//! Calculate heuristic HTTP cache expiration.
//!
//! ```rust
//! use cachecontrol_expiry::{expiry, Input};
//! let input: Input = serde_json::from_str(r##"{"date":100000,"modified":90000,"now":100010,"status":200,"has_expires":false}"##)?;
//! let result = expiry(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"101000"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub date: i64,
    pub modified: i64,
    pub now: i64,
    pub status: u16,
    pub has_expires: bool,
    pub cache_control: Option<String>,
}

/// Uses integer Unix seconds for Date, Last-Modified and observation time (1970–2099). Returns the Expires timestamp or null when the heuristic adds no header.
pub fn expiry(input: &Input) -> Result<Option<i64>, &'static str> {
    if [input.date, input.modified, input.now]
        .into_iter()
        .any(|s| !(0..4_102_444_800).contains(&s))
    {
        return Err("timestamp outside 1970–2099");
    }
    if input.has_expires
        || input
            .cache_control
            .as_deref()
            .is_some_and(|s| s != "public")
        || !matches!(
            input.status,
            200 | 203 | 204 | 206 | 300 | 301 | 404 | 405 | 410 | 414 | 501
        )
    {
        return Ok(None);
    }
    let lifetime_tenths = (input.date - input.modified).clamp(0, 864000);
    let age = (input.now - input.date).max(0);
    Ok((lifetime_tenths > age * 10).then_some(input.date + lifetime_tenths / 10))
}
