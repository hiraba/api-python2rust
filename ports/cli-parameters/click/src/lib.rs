//! Integer range conversion with Click's inclusive, exclusive and clamping modes.
//!
//! ```rust
//! use click_int_range::{convert, Input};
//! let input: Input = serde_json::from_str(r###"{"value":12,"min":0,"max":10,"clamp":true}"###)?;
//! let result = convert(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;
#[derive(Deserialize)]
#[serde(untagged)]
pub enum Integer {
    Number(i64),
    Text(String),
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub value: Integer,
    pub min: Option<i64>,
    pub max: Option<i64>,
    #[serde(default)]
    pub min_open: bool,
    #[serde(default)]
    pub max_open: bool,
    #[serde(default)]
    pub clamp: bool,
}
pub fn convert(i: &Input) -> Result<i64, &'static str> {
    let n = match &i.value {
        Integer::Number(n) => *n,
        Integer::Text(s) => s.trim().parse().map_err(|_| "Expected a decimal integer")?,
    };
    let lo = i
        .min
        .map(|n| n.checked_add(i.min_open as i64).ok_or("Empty range"))
        .transpose()?
        .unwrap_or(i64::MIN);
    let hi = i
        .max
        .map(|n| n.checked_sub(i.max_open as i64).ok_or("Empty range"))
        .transpose()?
        .unwrap_or(i64::MAX);
    if lo > hi {
        return Err("Empty range");
    }
    if !i.clamp && !(lo..=hi).contains(&n) {
        return Err("Integer is outside the specified range");
    }
    Ok(n.clamp(lo, hi))
}
