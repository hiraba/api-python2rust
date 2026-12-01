//! Append URL path segments.
//!
//! ```rust
//! use hyperlink_child_path::{child_path, Input};
//! let input: Input = serde_json::from_str(r##"{"origin":"https://example.org","segments":["api","a/b","東京"]}"##)?;
//! let result = child_path(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""https://example.org/api/a%2Fb/%E6%9D%B1%E4%BA%AC""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn percent(s: &str, safe: &[u8], plus: bool) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) || safe.contains(&b) {
            out.push(b as char);
        } else if plus && b == b' ' {
            out.push('+');
        } else {
            write!(out, "%{b:02X}").unwrap();
        }
    }
    out
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub origin: String,
    pub segments: Vec<String>,
}

/// Uses an HTTP(S) origin and escapes each supplied Unicode segment as an individual path component.
pub fn child_path(input: &Input) -> Result<String, &'static str> {
    let (scheme, host) = input.origin.split_once("://").ok_or("expected an origin")?;
    if !matches!(scheme, "http" | "https")
        || host.is_empty()
        || !host
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'-' | b'.'))
    {
        return Err("expected an HTTP origin with lowercase hostname");
    }
    if input.segments.iter().any(|s| s.contains('%')) {
        return Err("expected unescaped segments");
    }
    let mut result = input.origin.clone();
    for s in &input.segments {
        result.push('/');
        result.push_str(&percent(s, b"!$&'()*+,;=:@", false));
    }
    Ok(result)
}
