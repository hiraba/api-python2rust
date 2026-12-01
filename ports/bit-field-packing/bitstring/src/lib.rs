//! Pack signed and unsigned integer bit fields.
//!
//! ```rust
//! use bitstring_pack::{pack_fields, Input};
//! let input: Input = serde_json::from_str(r##"{"fields":[[false,3,5],[true,5,-3]]}"##)?;
//! let result = pack_fields(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[189]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub fields: Vec<(bool, u8, i64)>,
}

/// Accepts ordered (signed, width, value) triples with widths 1–63. Packs most-significant bit first and pads the last byte on the right with zeroes.
pub fn pack_fields(input: &Input) -> Result<Vec<u8>, &'static str> {
    let mut out = Vec::new();
    let mut used = 0;
    for &(signed, width, value) in &input.fields {
        if !(1..=63).contains(&width) {
            return Err("width outside 1–63");
        }
        let bound = 1i128 << (width - u8::from(signed));
        let min = if signed { -bound } else { 0 };
        if !(min..bound).contains(&i128::from(value)) {
            return Err("value does not fit field");
        }
        for bit in (0..width).rev() {
            if used == 0 {
                out.push(0);
            }
            let last = out.last_mut().unwrap();
            *last |= (((value as u64 >> bit) & 1) as u8) << (7 - used);
            used = (used + 1) % 8;
        }
    }
    Ok(out)
}
