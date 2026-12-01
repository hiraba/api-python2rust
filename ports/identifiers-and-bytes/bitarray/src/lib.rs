//! Render fixed-width integer bit arrays.
//!
//! ```rust
//! use bitarray_integer_bits::{integer_bits, Input};
//! let input: Input = serde_json::from_str(r##"{"value":"-3","length":8,"signed":true,"little":true}"##)?;
//! let result = integer_bits(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""10111111""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub value: String,
    pub length: u32,
    pub signed: bool,
    pub little: bool,
}

/// Supports 1 to 64 bits, signed two's complement or unsigned input, and either bit endianness. Pass the integer as a decimal string.
pub fn integer_bits(input: &Input) -> Result<String, &'static str> {
    let n = input.value.parse::<i128>().map_err(|_| "invalid integer")?;
    let w = input.length;
    if !(1..=64).contains(&w) {
        return Err("expected 1 to 64 bits");
    }
    let limit = 1i128 << (w - u32::from(input.signed));
    let min = if input.signed { -limit } else { 0 };
    if n < min || n >= limit {
        return Err("value does not fit");
    }
    let mut out = String::new();
    for i in 0..w {
        let j = if input.little { i } else { w - 1 - i };
        out.push(if n & (1i128 << j) != 0 { '1' } else { '0' });
    }
    Ok(out)
}
