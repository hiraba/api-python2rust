//! Translate simple CSS selectors to XPath.
//!
//! ```rust
//! use cssselect_selector_xpath::{selector_xpath, Input};
//! let input: Input = serde_json::from_str(r##"{"selector":"div#main > span.note"}"##)?;
//! let result = selector_xpath(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""descendant-or-self::div[@id = 'main']/span[@class and contains(@class, 'note') and contains(concat(' ', normalize-space(@class), ' '), ' note ')]""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub selector: String,
}

/// Supports ASCII tag, id and class selectors and direct-child chains.
pub fn selector_xpath(input: &Input) -> Result<String, &'static str> {
    let mut parts = Vec::new();
    for raw in input.selector.split('>') {
        let s = raw.trim();
        if s.is_empty() {
            return Err("empty selector");
        }
        let at = s.find(['#', '.']).unwrap_or(s.len());
        let (tag, filter) = s.split_at(at);
        let ident = |v: &str| {
            !v.is_empty()
                && v.bytes().next().unwrap().is_ascii_alphabetic()
                && v.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
        };
        if !(tag.is_empty() || tag == "*" || ident(tag)) {
            return Err("invalid tag");
        }
        let mut xpath = if tag.is_empty() { "*" } else { tag }.to_string();
        if !filter.is_empty() {
            let v = &filter[1..];
            if !ident(v) {
                return Err("invalid filter");
            }
            if filter.starts_with('#') {
                xpath.push_str(&format!("[@id = '{v}']"));
            } else {
                xpath.push_str(&format!("[@class and contains(@class, '{v}') and contains(concat(' ', normalize-space(@class), ' '), ' {v} ')]"));
            }
        }
        parts.push(xpath);
    }
    Ok(format!("descendant-or-self::{}", parts.join("/")))
}
