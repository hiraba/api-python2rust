//! Select names using shell wildcards.
//!
//! ```rust
//! use wcmatch_wildcard_select::{wildcard_select, Input};
//! let input: Input = serde_json::from_str(r##"{"names":["a.rs",".x.rs","x.ts"],"pattern":"*.rs"}"##)?;
//! let result = wildcard_select(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["a.rs",".x.rs"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub names: Vec<String>,
    pub pattern: String,
}

/// Matches case-sensitive ASCII names using literal characters, star and question mark. Leading dots can be matched.
pub fn wildcard_select(input: &Input) -> Result<Vec<String>, &'static str> {
    let mut pattern = String::from("(?s)\\A");
    for c in input.pattern.chars() {
        if !c.is_ascii() || matches!(c, '[' | ']' | '\\') {
            return Err("unsupported pattern");
        }
        match c {
            '*' => pattern.push_str(".*"),
            '?' => pattern.push('.'),
            _ => pattern.push_str(&regex::escape(&c.to_string())),
        }
    }
    pattern.push_str("\\z");
    let re = regex::Regex::new(&pattern).map_err(|_| "pattern too large")?;
    if input.names.iter().any(|s| !s.is_ascii()) {
        return Err("expected ASCII names");
    }
    Ok(input
        .names
        .iter()
        .filter(|s| re.is_match(s))
        .cloned()
        .collect())
}
