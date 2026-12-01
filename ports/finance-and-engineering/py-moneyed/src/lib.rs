//! Convert decimal money to minor units.
//!
//! ```rust
//! use py_moneyed_minor_units::{minor_units, Input};
//! let input: Input = serde_json::from_str(r##"{"amount":"-3.219","currency":"USD"}"##)?;
//! let result = minor_units(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"-321"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub amount: String,
    pub currency: String,
}

/// Accepts plain signed decimals in USD, EUR, GBP, CHF, JPY, KRW, KWD or BHD. Fractional minor units truncate toward zero.
pub fn minor_units(input: &Input) -> Result<i64, &'static str> {
    let places = match input.currency.as_str() {
        "USD" | "EUR" | "GBP" | "CHF" => 2,
        "JPY" | "KRW" => 0,
        "KWD" | "BHD" => 3,
        _ => return Err("unsupported currency"),
    };
    let s = input
        .amount
        .strip_prefix(['-', '+'])
        .unwrap_or(&input.amount);
    let (w, f) = s.split_once('.').unwrap_or((s, ""));
    if (w.is_empty() && f.is_empty()) || !w.bytes().chain(f.bytes()).all(|c| c.is_ascii_digit()) {
        return Err("invalid decimal");
    }
    let w = if w.is_empty() { "0" } else { w };
    let digits = format!("{w}{:0<places$}", &f[..places.min(f.len())]);
    let signed = if input.amount.starts_with('-') {
        format!("-{digits}")
    } else {
        digits
    };
    signed.parse().map_err(|_| "amount outside i64 range")
}
