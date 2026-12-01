//! Compute the Git identifier of a blob.
//!
//! ```rust
//! use dulwich_blob_id::{blob_id, Input};
//! let input: Input = serde_json::from_str(r##"{"data":[104,101,108,108,111,10]}"##)?;
//! let result = blob_id(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""ce013625030ba8dba906f756967f9e9ca394464a""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub data: Vec<u8>,
}

/// Computes the classic SHA-1 Git object ID for arbitrary bytes, including the blob header and exact byte length.
pub fn blob_id(input: &Input) -> Result<String, &'static str> {
    use sha1::{Digest, Sha1};
    let mut hash = Sha1::new();
    hash.update(format!("blob {}\0", input.data.len()));
    hash.update(&input.data);
    Ok(format!("{:x}", hash.finalize()))
}
