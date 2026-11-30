//! Format nonnegative byte counts with Rich's decimal SI units.
//!
//! ```rust
//! use rich_filesize::{decimal, Input};
//! let input: Input = serde_json::from_str(r###"{"size":1250000,"precision":2}"###)?;
//! let result = decimal(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub size: u64,
    pub precision: Option<usize>,
    pub separator: Option<String>,
}
pub fn decimal(i: &Input) -> Result<String, &'static str> {
    let precision = i.precision.unwrap_or(1);
    if precision > 12 {
        return Err("Precision must be at most 12");
    }
    if i.size == 1 {
        return Ok("1 byte".into());
    }
    if i.size < 1000 {
        return Ok(format!("{} bytes", i.size));
    }
    let mut divisor = 1000u64;
    let mut suffix = "kB";
    for next in ["MB", "GB", "TB", "PB", "EB"] {
        if i.size / divisor < 1000 {
            break;
        }
        divisor *= 1000;
        suffix = next;
    }
    let number = format!("{:.*}", precision, i.size as f64 / divisor as f64);
    let (int, rest) = number
        .split_once('.')
        .map_or((number.as_str(), None), |(a, b)| (a, Some(b)));
    let mut value = String::new();
    for (at, c) in int.chars().enumerate() {
        if at != 0 && (int.len() - at).is_multiple_of(3) {
            value.push(',')
        }
        value.push(c)
    }
    if let Some(frac) = rest {
        value.push('.');
        value.push_str(frac)
    }
    Ok(format!(
        "{value}{}{suffix}",
        i.separator.as_deref().unwrap_or(" ")
    ))
}
