//! Bump semantic versions.
//!
//! ```rust
//! use semver_bump::{bump, Input};
//! let input: Input = serde_json::from_str(r##"{"version":"1.9.3-rc.1","part":"minor"}"##)?;
//! let result = bump(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""1.10.0""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub version: String,
    pub part: String,
}

/// Supports valid SemVer 2 versions with 64-bit core components. A bump clears prerelease and build metadata.
pub fn bump(input: &Input) -> Result<String, &'static str> {
    let v = semver::Version::parse(&input.version).map_err(|_| "invalid semantic version")?;
    let mut parts = [v.major, v.minor, v.patch];
    let i = match input.part.as_str() {
        "major" => 0,
        "minor" => 1,
        "patch" => 2,
        _ => return Err("unknown component"),
    };
    parts[i] = parts[i].checked_add(1).ok_or("component overflow")?;
    parts[i + 1..].fill(0);
    Ok(format!("{}.{}.{}", parts[0], parts[1], parts[2]))
}
