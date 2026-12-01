//! Encode canonical CBOR bytes.
//!
//! ```rust
//! use cbor2_canonical_bytes::{canonical_bytes, Input};
//! let input: Input = serde_json::from_str(r##"{"value":{"z":[1,-25,true],"aa":null}}"##)?;
//! let result = canonical_bytes(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[162,97,122,131,1,56,24,245,98,97,97,246]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn head(major: u8, n: u64, out: &mut Vec<u8>) {
    let prefix = major << 5;
    match n {
        0..=23 => out.push(prefix + n as u8),
        24..=255 => out.extend([prefix + 24, n as u8]),
        256..=65535 => {
            out.push(prefix + 25);
            out.extend((n as u16).to_be_bytes());
        }
        65536..=4294967295 => {
            out.push(prefix + 26);
            out.extend((n as u32).to_be_bytes());
        }
        _ => {
            out.push(prefix + 27);
            out.extend(n.to_be_bytes());
        }
    }
}
fn encode(v: &serde_json::Value, out: &mut Vec<u8>) -> Result<(), &'static str> {
    use serde_json::Value::*;
    match v {
        Null => out.push(0xf6),
        Bool(b) => out.push(if *b { 0xf5 } else { 0xf4 }),
        Number(n) => {
            if let Some(u) = n.as_u64() {
                head(0, u, out)
            } else if let Some(i) = n.as_i64() {
                head(1, (-1 - i) as u64, out)
            } else {
                return Err("expected an integer");
            }
        }
        String(s) => {
            head(3, s.len() as u64, out);
            out.extend(s.as_bytes());
        }
        Array(a) => {
            head(4, a.len() as u64, out);
            for x in a {
                encode(x, out)?;
            }
        }
        Object(o) => {
            head(5, o.len() as u64, out);
            let mut entries: Vec<_> = o.iter().collect();
            entries.sort_unstable_by(|(a, _), (b, _)| (a.len(), *a).cmp(&(b.len(), *b)));
            for (k, v) in entries {
                head(3, k.len() as u64, out);
                out.extend(k.as_bytes());
                encode(v, out)?;
            }
        }
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub value: serde_json::Value,
}

/// Encodes JSON nulls, booleans, 64-bit integers, UTF-8 strings, arrays and text-keyed maps using canonical key order.
pub fn canonical_bytes(input: &Input) -> Result<Vec<u8>, &'static str> {
    let mut out = Vec::new();
    encode(&input.value, &mut out)?;
    Ok(out)
}
