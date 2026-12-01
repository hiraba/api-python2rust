//! Hash Kafka message keys for partitioning.
//!
//! ```rust
//! use kafka_key_hash::{key_hash, Input};
//! let input: Input = serde_json::from_str(r##"{"key":[114,117,115,116]}"##)?;
//! let result = key_hash(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"2360595534"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub key: Vec<u8>,
}

/// Accepts a byte array and returns the unsigned 32-bit Kafka-compatible Murmur2 key hash.
pub fn key_hash(input: &Input) -> Result<u32, &'static str> {
    const M: u32 = 0x5bd1e995;
    let mut hash =
        0x9747b28c ^ u32::try_from(input.key.len()).map_err(|_| "key exceeds 32-bit length")?;
    let (chunks, tail) = input.key.as_chunks::<4>();
    for &chunk in chunks {
        let k = u32::from_le_bytes(chunk).wrapping_mul(M);
        hash = hash.wrapping_mul(M) ^ (k ^ (k >> 24)).wrapping_mul(M);
    }
    if !tail.is_empty() {
        for (index, &byte) in tail.iter().enumerate() {
            hash ^= u32::from(byte) << (8 * index);
        }
        hash = hash.wrapping_mul(M);
    }
    hash = (hash ^ (hash >> 13)).wrapping_mul(M);
    Ok(hash ^ (hash >> 15))
}
