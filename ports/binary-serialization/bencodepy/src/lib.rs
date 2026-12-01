//! Encode sorted bencode dictionaries.
//!
//! ```rust
//! use bencodepy_encode::{encode, Input};
//! let input: Input = serde_json::from_str(r##"{"value":{"name":"猫","sizes":[12,-3]}}"##)?;
//! let result = encode(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[100,52,58,110,97,109,101,51,58,231,140,171,53,58,115,105,122,101,115,108,105,49,50,101,105,45,51,101,101,101]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn string(s: &str, out: &mut Vec<u8>) {
    out.extend(s.len().to_string().bytes());
    out.push(b':');
    out.extend(s.bytes());
}
fn encode_value(v: &serde_json::Value, out: &mut Vec<u8>) -> Result<(), &'static str> {
    use serde_json::Value::*;
    match v {
        String(s) => string(s, out),
        Number(n) if n.is_i64() || n.is_u64() => {
            out.push(b'i');
            out.extend(n.to_string().bytes());
            out.push(b'e');
        }
        Array(a) => {
            out.push(b'l');
            for x in a {
                encode_value(x, out)?;
            }
            out.push(b'e');
        }
        Object(o) => {
            out.push(b'd');
            let mut keys: Vec<_> = o.keys().collect();
            keys.sort_unstable();
            for k in keys {
                string(k, out);
                encode_value(&o[k], out)?;
            }
            out.push(b'e');
        }
        _ => return Err("unsupported bencode value"),
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub value: serde_json::Value,
}

/// Encodes UTF-8 strings, integers, lists and dictionaries with lexicographically sorted UTF-8 keys.
pub fn encode(input: &Input) -> Result<Vec<u8>, &'static str> {
    let mut out = Vec::new();
    encode_value(&input.value, &mut out)?;
    Ok(out)
}
