//! Size multipart upload chunks.
//!
//! ```rust
//! use s3transfer_chunks::{chunk_size, Input};
//! let input: Input = serde_json::from_str(r##"{"current":8388608,"size":100000000000}"##)?;
//! let result = chunk_size(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"16777216"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub current: u64,
    pub size: Option<u64>,
}

/// Uses default part-count and size limits with a positive proposed chunk size and optional total length in bytes.
pub fn chunk_size(input: &Input) -> Result<u64, &'static str> {
    let mut chunk = input.current;
    if chunk == 0 {
        return Err("chunk size must be positive");
    }
    if let Some(size) = input.size {
        while size.div_ceil(chunk) > 10_000 {
            chunk *= 2;
        }
    }
    Ok(chunk.clamp(5 << 20, 5 << 30))
}
