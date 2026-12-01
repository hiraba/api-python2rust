//! Encode an ASN.1 object identifier in DER.
//!
//! ```rust
//! use pyasn1_der_oid::{der_oid, Input};
//! let input: Input = serde_json::from_str(r##"{"arcs":[1,2,840,113549]}"##)?;
//! let result = der_oid(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[6,6,42,134,72,134,247,13]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn arc(mut n: u128, out: &mut Vec<u8>) {
    let mut bytes = [0u8; 19];
    let mut i = 18;
    bytes[i] = (n & 127) as u8;
    n >>= 7;
    while n != 0 {
        i -= 1;
        bytes[i] = 128 | (n & 127) as u8;
        n >>= 7;
    }
    out.extend(&bytes[i..]);
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub arcs: Vec<u64>,
}

/// Accepts numeric arcs up to unsigned 64-bit values and applies DER tag and length encoding.
pub fn der_oid(input: &Input) -> Result<Vec<u8>, &'static str> {
    let [first, second, rest @ ..] = input.arcs.as_slice() else {
        return Err("need at least two arcs");
    };
    if *first > 2 || (*first < 2 && *second > 39) {
        return Err("invalid leading arcs");
    }
    let mut content = Vec::new();
    arc(*first as u128 * 40 + *second as u128, &mut content);
    for &n in rest {
        arc(n.into(), &mut content);
    }
    let mut out = vec![6];
    if content.len() < 128 {
        out.push(content.len() as u8);
    } else {
        let size = content.len().to_be_bytes();
        let start = size.iter().position(|&b| b != 0).unwrap();
        out.push(128 + (size.len() - start) as u8);
        out.extend(&size[start..]);
    }
    out.extend(content);
    Ok(out)
}
