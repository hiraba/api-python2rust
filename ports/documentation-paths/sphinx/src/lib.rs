//! Filter documentation paths by glob.
//!
//! ```rust
//! use sphinx_path_filter::{filter_paths, Input};
//! let input: Input = serde_json::from_str(r#"{"paths":["docs/a.rst","docs/api/a.rst","docs/x.md"],"pattern":"docs/*.rst"}"#)?;
//! let result = filter_paths(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["docs/a.rst"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub paths: Vec<String>,
    pub pattern: String,
}

/// Supports literals, ?, *, and ** in POSIX paths without line terminators. A single star stays within a path segment.
pub fn filter_paths(input: &Input) -> Result<Vec<String>, &'static str> {
    if input.pattern.contains(['[', '\r', '\n'])
        || input.paths.iter().any(|p| p.contains(['\r', '\n']))
    {
        return Err("Unsupported character class or line terminator");
    }
    let mut regex = String::from(r"\A");
    let mut chars = input.pattern.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '*' if chars.next_if_eq(&'*').is_some() => regex.push_str(".*"),
            '*' => regex.push_str("[^/]*"),
            '?' => regex.push_str("[^/]"),
            _ => regex.push_str(&regex::escape(&c.to_string())),
        }
    }
    regex.push_str(r"\z");
    let matcher = regex::Regex::new(&regex).map_err(|_| "Pattern exceeds regex limits")?;
    Ok(input
        .paths
        .iter()
        .filter(|p| matcher.is_match(p))
        .cloned()
        .collect())
}
