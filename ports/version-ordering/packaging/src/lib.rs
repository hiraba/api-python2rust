//! Normalize PEP 440 versions and return them in stable precedence order.
//!
//! ```rust
//! use packaging_versions::{sort_versions, Input};
//! let input: Input = serde_json::from_str(r###"{"versions":["2.0","1.0rc1","v1.0","1.0.post1"]}"###)?;
//! let result = sort_versions(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use pep440_rs::Version;
use serde::Deserialize;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub versions: Vec<String>,
}
pub fn sort_versions(i: &Input) -> Result<Vec<String>, &'static str> {
    let mut v = i
        .versions
        .iter()
        .map(|s| s.parse::<Version>())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| "Invalid PEP 440 version")?;
    v.sort();
    Ok(v.into_iter().map(|n| n.to_string()).collect())
}
