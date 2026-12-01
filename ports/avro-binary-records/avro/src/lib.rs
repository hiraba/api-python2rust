//! Encode a typed Avro binary record.
//!
//! ```rust
//! use avro_record::{encode_record, Input};
//! let input: Input = serde_json::from_str(r##"{"id":-3,"name":"Ada","scores":[10,-1]}"##)?;
//! let result = encode_record(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[5,6,65,100,97,4,20,1,0]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn long(n: i64, out: &mut Vec<u8>) {
    let mut bits = ((n as u64) << 1) ^ ((n >> 63) as u64);
    while bits >= 128 {
        out.push((bits as u8 & 127) | 128);
        bits >>= 7;
    }
    out.push(bits as u8);
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub id: i64,
    pub name: String,
    pub scores: Vec<i32>,
}

/// Uses an ordered record schema with an id (long), name (string) and scores (array of int). Returns raw Avro datum bytes.
pub fn encode_record(input: &Input) -> Result<Vec<u8>, &'static str> {
    let mut out = Vec::new();
    long(input.id, &mut out);
    long(
        i64::try_from(input.name.len()).map_err(|_| "name too long")?,
        &mut out,
    );
    out.extend(input.name.as_bytes());
    if !input.scores.is_empty() {
        long(
            i64::try_from(input.scores.len()).map_err(|_| "too many scores")?,
            &mut out,
        );
        for &v in &input.scores {
            long(i64::from(v), &mut out);
        }
    }
    long(0, &mut out);
    Ok(out)
}
