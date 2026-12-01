//! Calculate an AWS Glacier SHA-256 tree hash.
//!
//! ```rust
//! use botocore_tree_hash::{tree_hash, Input};
//! let input: Input = serde_json::from_str(r##"{"segments":["one","two"]}"##)?;
//! let result = tree_hash(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""25b6746d5172ed6352966a013d93ac846e1110d5a25e8f183b5931f4688842a1""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub segments: Vec<String>,
}

/// Concatenates UTF-8 segments, hashes 1 MiB leaves and combines sibling digests. Supports up to 8 MiB of text.
pub fn tree_hash(input: &Input) -> Result<String, &'static str> {
    use sha2::{Digest, Sha256};
    let n = input.segments.iter().map(String::len).sum::<usize>();
    if n > 8 << 20 {
        return Err("input exceeds 8 MiB");
    }
    let data = input.segments.concat();
    let mut level: Vec<_> = data
        .as_bytes()
        .chunks(1 << 20)
        .map(Sha256::digest)
        .collect();
    if level.is_empty() {
        level.push(Sha256::digest([]));
    }
    while level.len() > 1 {
        level = level
            .chunks(2)
            .map(|pair| {
                if pair.len() == 1 {
                    pair[0]
                } else {
                    let mut hash = Sha256::new();
                    hash.update(pair[0]);
                    hash.update(pair[1]);
                    hash.finalize()
                }
            })
            .collect();
    }
    Ok(format!("{:x}", level[0]))
}
