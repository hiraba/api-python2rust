//! Expand RFC 6570 query templates.
//!
//! ```rust
//! use uritemplate_expand_query::{expand_query, Input};
//! let input: Input = serde_json::from_str(r##"{"template":"/items{?q,page}","values":{"q":"茶 / tea","page":"2"}}"##)?;
//! let result = expand_query(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""/items?q=%E8%8C%B6%20%2F%20tea&page=2""##)?;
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
    pub template: String,
    pub values: std::collections::BTreeMap<String, String>,
}

/// Supports the {?a,b} and {&a,b} operators with named scalar string variables and literal text.
pub fn expand_query(input: &Input) -> Result<String, &'static str> {
    let mut text = input.template.as_str();
    let mut result = String::new();
    while let Some((prefix, rest)) = text.split_once('{') {
        result.push_str(prefix);
        let (expr, tail) = rest.split_once('}').ok_or("unclosed template")?;
        let op = expr.chars().next().ok_or("empty expression")?;
        if !matches!(op, '?' | '&') {
            return Err("expected query operator");
        }
        let mut first = true;
        for k in expr[1..].split(',') {
            if k.is_empty() || !k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
                return Err("invalid variable");
            }
            if let Some(v) = input.values.get(k) {
                result.push(if first { op } else { '&' });
                first = false;
                result.push_str(k);
                result.push('=');
                result.push_str(&percent(v, b"", false));
            }
        }
        text = tail;
    }
    result.push_str(text);
    Ok(result)
}
