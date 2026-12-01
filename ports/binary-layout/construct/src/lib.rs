//! Encode a length-prefixed UTF-8 string array.
//!
//! ```rust
//! use construct_prefixed_strings::{prefixed_strings, Input};
//! let input: Input = serde_json::from_str(r##"{"strings":["ab","雪"]}"##)?;
//! let result = prefixed_strings(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[2,2,97,98,3,233,155,170]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn prefix(mut n: usize, out: &mut Vec<u8>) {
    while n >= 128 {
        out.push((n as u8 & 127) | 128);
        n >>= 7;
    }
    out.push(n as u8);
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub strings: Vec<String>,
}

/// Uses unsigned LEB128 for the item count and for each byte length.
pub fn prefixed_strings(input: &Input) -> Result<Vec<u8>, &'static str> {
    let mut out = Vec::new();
    prefix(input.strings.len(), &mut out);
    for s in &input.strings {
        prefix(s.len(), &mut out);
        out.extend(s.bytes());
    }
    Ok(out)
}
