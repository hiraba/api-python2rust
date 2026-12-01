//! Encode ordered URL query pairs.
//!
//! ```rust
//! use furl_query_string::{query_string, Input};
//! let input: Input = serde_json::from_str(r##"{"pairs":[["tag","tea & milk"],["tag","雪"]]}"##)?;
//! let result = query_string(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""tag=tea+%26+milk&tag=%E9%9B%AA""##)?;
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
    pub pairs: Vec<[String; 2]>,
}

/// Preserves repeated keys, quotes UTF-8 values and writes spaces as plus signs.
pub fn query_string(input: &Input) -> Result<String, &'static str> {
    Ok(input
        .pairs
        .iter()
        .map(|[k, v]| format!("{}={}", percent(k, b"", true), percent(v, b"", true)))
        .collect::<Vec<_>>()
        .join("&"))
}
