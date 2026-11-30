//! Parse finite byte quantities using Pydantic's SI, IEC and bit unit multipliers.
//!
//! ```rust
//! use pydantic_bytes::{parse_bytes, Input};
//! let input: Input = serde_json::from_str(r###"{"value":"1.5 MiB"}"###)?;
//! let result = parse_bytes(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;
#[derive(Deserialize)]
#[serde(untagged)]
pub enum Quantity {
    Integer(i64),
    Text(String),
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub value: Quantity,
}
pub fn parse_bytes(i: &Input) -> Result<i64, &'static str> {
    let s = match &i.value {
        Quantity::Integer(n) if *n >= 0 => return Ok(*n),
        Quantity::Integer(_) => return Err("Byte count must be nonnegative"),
        Quantity::Text(s) => s.trim(),
    };
    if let Ok(n) = s.parse::<i64>() {
        return (n >= 0)
            .then_some(n)
            .ok_or("Byte count must be nonnegative");
    }
    let end = s
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(s.len());
    let value: f64 = s[..end]
        .parse()
        .map_err(|_| "Expected an unsigned decimal quantity")?;
    let unit = s[end..].trim().to_ascii_lowercase();
    let (prefix, divisor) = if let Some(p) = unit.strip_suffix("bit") {
        (p, 8.0)
    } else {
        (unit.strip_suffix('b').unwrap_or(&unit), 1.0)
    };
    let (prefix, base) = match prefix.strip_suffix('i') {
        Some(p) if !p.is_empty() && (unit.ends_with('b') || unit.ends_with("bit")) => {
            (p, 1024.0_f64)
        }
        _ => (prefix, 1000.0_f64),
    };
    let exp = match prefix {
        "" => 0,
        "k" => 1,
        "m" => 2,
        "g" => 3,
        "t" => 4,
        "p" => 5,
        "e" => 6,
        _ => return Err("Unknown byte unit"),
    };
    let bytes = value * (base.powi(exp) / divisor);
    if !bytes.is_finite() || bytes >= 2f64.powi(63) {
        return Err("Byte count exceeds i64");
    }
    Ok(bytes as i64)
}
