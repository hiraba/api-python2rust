//! Discover regular Python packages from a file listing.
//!
//! ```rust
//! use setuptools_packages::{find_packages, Input};
//! let input: Input = serde_json::from_str(r##"{"files":["kit/__init__.py","kit/io/__init__.py","src/other/__init__.py"]}"##)?;
//! let result = find_packages(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["kit","kit.io"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub files: Vec<String>,
}

/// Accepts relative POSIX file paths and returns sorted regular package names using the default exclusions. Each ancestor must contain __init__.py.
pub fn find_packages(input: &Input) -> Result<Vec<String>, &'static str> {
    use std::collections::BTreeSet;
    let mut packages = BTreeSet::new();
    for path in &input.files {
        if path
            .split('/')
            .any(|v| v.is_empty() || matches!(v, "." | "..") || v.contains(['\\', '\0']))
        {
            return Err("expected relative POSIX file names");
        }
        if let Some(dir) = path.strip_suffix("/__init__.py") {
            packages.insert(dir);
        }
    }
    let mut found = Vec::new();
    for dir in &packages {
        let mut path = *dir;
        if dir.split('/').any(|s| s.contains('.')) {
            continue;
        }
        while let Some((parent, _)) = path.rsplit_once('/') {
            if !packages.contains(parent) {
                break;
            }
            path = parent;
        }
        let name = dir.replace('/', ".");
        if !path.contains('/') && name != "ez_setup" && !name.ends_with("__pycache__") {
            found.push(name);
        }
    }
    found.sort();
    Ok(found)
}
