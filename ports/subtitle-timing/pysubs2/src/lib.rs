//! Format subtitle timestamps for SubRip.
//!
//! ```rust
//! use pysubs2_srt_time::{srt_time, Input};
//! let input: Input = serde_json::from_str(r##"{"milliseconds":3723456}"##)?;
//! let result = srt_time(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""01:02:03,456""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub milliseconds: u64,
}

/// Converts nonnegative integer milliseconds through 99:59:59,999 to an SRT timestamp.
pub fn srt_time(input: &Input) -> Result<String, &'static str> {
    let n = input.milliseconds;
    if n > 359999999 {
        return Err("timestamp exceeds 99 hours");
    }
    Ok(format!(
        "{:02}:{:02}:{:02},{:03}",
        n / 3600000,
        n / 60000 % 60,
        n / 1000 % 60,
        n % 1000
    ))
}
