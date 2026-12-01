//! Encode MessagePack scalars and arrays.
//!
//! ```rust
//! use msgpack_pack::{pack, Input};
//! let input: Input = serde_json::from_str(r##"{"value":[1,-45,"猫",true,null]}"##)?;
//! let result = pack(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[149,1,208,211,163,231,140,171,195,192]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn integer(n: &serde_json::Number, out: &mut Vec<u8>) {
    if let Some(v) = n.as_u64() {
        match v {
            0..=127 => out.push(v as u8),
            128..=255 => out.extend([0xcc, v as u8]),
            256..=65535 => {
                out.push(0xcd);
                out.extend((v as u16).to_be_bytes());
            }
            65536..=4294967295 => {
                out.push(0xce);
                out.extend((v as u32).to_be_bytes());
            }
            _ => {
                out.push(0xcf);
                out.extend(v.to_be_bytes());
            }
        }
    } else if let Some(v) = n.as_i64() {
        if v >= -32 {
            out.push(v as u8);
        } else if v >= -128 {
            out.extend([0xd0, v as u8]);
        } else if v >= -32768 {
            out.push(0xd1);
            out.extend((v as i16).to_be_bytes());
        } else if v >= i64::from(i32::MIN) {
            out.push(0xd2);
            out.extend((v as i32).to_be_bytes());
        } else {
            out.push(0xd3);
            out.extend(v.to_be_bytes());
        }
    } else {
        out.push(0xcb);
        out.extend(n.as_f64().unwrap().to_be_bytes());
    }
}
fn encode(v: &serde_json::Value, depth: u8, out: &mut Vec<u8>) -> Result<(), &'static str> {
    use serde_json::Value;
    if depth > 64 {
        return Err("nesting exceeds 64 levels");
    }
    match v {
        Value::Null => out.push(0xc0),
        Value::Bool(b) => out.push(if *b { 0xc3 } else { 0xc2 }),
        Value::Number(n) => integer(n, out),
        Value::String(s) => {
            let n = u32::try_from(s.len()).map_err(|_| "string too long")?;
            match n {
                0..=31 => out.push(0xa0 | n as u8),
                32..=255 => out.extend([0xd9, n as u8]),
                256..=65535 => {
                    out.push(0xda);
                    out.extend((n as u16).to_be_bytes());
                }
                _ => {
                    out.push(0xdb);
                    out.extend(n.to_be_bytes());
                }
            }
            out.extend(s.as_bytes());
        }
        Value::Array(items) => {
            let n = u32::try_from(items.len()).map_err(|_| "array too long")?;
            match n {
                0..=15 => out.push(0x90 | n as u8),
                16..=65535 => {
                    out.push(0xdc);
                    out.extend((n as u16).to_be_bytes());
                }
                _ => {
                    out.push(0xdd);
                    out.extend(n.to_be_bytes());
                }
            }
            for item in items {
                encode(item, depth + 1, out)?;
            }
        }
        Value::Object(_) => return Err("map encoding is outside this API"),
    };
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub value: serde_json::Value,
}

/// Supports nulls, booleans, signed and unsigned 64-bit integers, float64 values, UTF-8 strings and nested arrays up to 64 levels.
pub fn pack(input: &Input) -> Result<Vec<u8>, &'static str> {
    let mut bytes = Vec::new();
    encode(&input.value, 0, &mut bytes)?;
    Ok(bytes)
}
