//! Infer built-in compression from POSIX paths.
//!
//! ```rust
//! use fsspec_compression::{infer_compression, Input};
//! let input: Input = serde_json::from_str(r#"{"path":"records/archive.TAR.GZ"}"#)?;
//! let result = infer_compression(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#""gzip""#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub path: String,
}

/// Uses the built-in gzip, bzip2, zip, lzma and xz registry. Unknown suffixes return null.
pub fn infer_compression(input: &Input) -> Result<Option<&'static str>, &'static str> {
    let name = input.path.rsplit('/').next().unwrap_or("");
    let Some((stem, ext)) = name.rsplit_once('.') else {
        return Ok(None);
    };
    if stem.trim_start_matches('.').is_empty() {
        return Ok(None);
    }
    Ok(match ext.to_ascii_lowercase().as_str() {
        "gz" => Some("gzip"),
        "bz2" => Some("bz2"),
        "zip" => Some("zip"),
        "lzma" => Some("lzma"),
        "xz" => Some("xz"),
        _ => None,
    })
}
