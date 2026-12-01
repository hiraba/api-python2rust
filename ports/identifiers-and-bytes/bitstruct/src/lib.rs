//! Pack variable-width unsigned fields.
//!
//! ```rust
//! use bitstruct_pack_unsigned::{pack_unsigned, Input};
//! let input: Input = serde_json::from_str(r##"{"widths":[3,5,4],"values":[5,17,9]}"##)?;
//! let result = pack_unsigned(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[177,144]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub widths: Vec<u32>,
    pub values: Vec<u64>,
}

/// Packs 1–64 bit fields most significant bit first and zero-pads the final byte.
pub fn pack_unsigned(input: &Input) -> Result<Vec<u8>, &'static str> {
    if input.widths.len() != input.values.len() {
        return Err("expected one value per field");
    }
    let mut out = Vec::new();
    let mut count = 0;
    let mut byte = 0;
    for (&width, &value) in input.widths.iter().zip(&input.values) {
        if !(1..=64).contains(&width) || width < 64 && value >= (1 << width) {
            return Err("field does not fit");
        }
        for i in (0..width).rev() {
            byte = (byte << 1) | ((value >> i) & 1) as u8;
            count += 1;
            if count == 8 {
                out.push(byte);
                byte = 0;
                count = 0;
            }
        }
    }
    if count > 0 {
        out.push(byte << (8 - count));
    }
    Ok(out)
}
