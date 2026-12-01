//! Encode integer OSC messages.
//!
//! ```rust
//! use python_osc_int_message::{int_message, Input};
//! let input: Input = serde_json::from_str(r##"{"address":"/tea/count","values":[2,-3]}"##)?;
//! let result = int_message(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[47,116,101,97,47,99,111,117,110,116,0,0,44,105,105,0,0,0,0,2,255,255,255,253]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn write_string(buf: &mut Vec<u8>, s: &str) {
    buf.extend(s.bytes());
    buf.push(0);
    buf.resize(buf.len().next_multiple_of(4), 0);
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub address: String,
    pub values: Vec<i32>,
}

/// Writes an OSC address, an int32 type-tag string and big-endian arguments with four-byte string alignment.
pub fn int_message(input: &Input) -> Result<Vec<u8>, &'static str> {
    if !input.address.starts_with('/') || input.address.contains('\0') {
        return Err("invalid OSC address");
    }
    let mut out = Vec::new();
    write_string(&mut out, &input.address);
    write_string(&mut out, &format!(",{}", "i".repeat(input.values.len())));
    for n in &input.values {
        out.extend(n.to_be_bytes());
    }
    Ok(out)
}
