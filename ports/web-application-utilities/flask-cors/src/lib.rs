//! Match an explicit CORS origin.
//!
//! ```rust
//! use flask_cors_origin_match::{origin_match, Input};
//! let input: Input = serde_json::from_str(r##"{"allowed":["https://example.org"],"origin":"https://EXAMPLE.org","send_wildcard":false}"##)?;
//! let result = origin_match(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["https://EXAMPLE.org"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub allowed: Vec<String>,
    pub origin: String,
    pub send_wildcard: bool,
}

/// Matches literal ASCII HTTP(S) origins and the wildcard against a supplied request origin. Returns the allowed header values or null.
pub fn origin_match(input: &Input) -> Result<Option<Vec<String>>, &'static str> {
    let literal = |s: &str| {
        s.strip_prefix("https://")
            .or_else(|| s.strip_prefix("http://"))
            .is_some_and(|host| {
                !host.is_empty()
                    && host
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b':' | b'-'))
            })
    };
    if !literal(&input.origin) || input.allowed.iter().any(|s| s != "*" && !literal(s)) {
        return Err("expected literal HTTP origins or wildcard");
    }
    let any = input.allowed.iter().any(|s| s == "*");
    if any && input.send_wildcard {
        return Ok(Some(vec!["*".to_owned()]));
    }
    Ok((any
        || input
            .allowed
            .iter()
            .any(|s| s.eq_ignore_ascii_case(&input.origin)))
    .then(|| vec![input.origin.clone()]))
}
