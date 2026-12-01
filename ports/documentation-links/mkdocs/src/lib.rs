//! Resolve links between documentation pages.
//!
//! ```rust
//! use mkdocs_relative_url::{relative_url, Input};
//! let input: Input = serde_json::from_str(r##"{"url":"guide/setup/","other":"api/index.html"}"##)?;
//! let result = relative_url(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""../guide/setup/""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn parts(path: &str) -> Vec<&str> {
    let mut result = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                result.pop();
            }
            _ => result.push(part),
        }
    }
    result
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub url: String,
    pub other: String,
}

/// Normalizes slash-separated site paths, treats a dotted source basename as a file and preserves destination directory slashes. Accepts at most one leading slash.
pub fn relative_url(input: &Input) -> Result<String, &'static str> {
    if input.url.starts_with("//") || input.other.starts_with("//") {
        return Err("expected site paths");
    }
    let mut other = input.other.as_str();
    if other.rsplit('/').next().is_some_and(|s| s.contains('.')) {
        other = other.rsplit_once('/').map_or("", |(dir, _)| dir);
    }
    let from = parts(other);
    let to = parts(&input.url);
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut relative = vec![".."; from.len() - common];
    relative.extend_from_slice(&to[common..]);
    let mut result = relative.join("/");
    if result.is_empty() {
        result.push('.');
    }
    if input.url.ends_with('/') {
        result.push('/');
    }
    Ok(result)
}
