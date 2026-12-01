//! Match public suffix rules.
//!
//! ```rust
//! use publicsuffix2_suffix_match::{suffix_match, Input};
//! let input: Input = serde_json::from_str(r##"{"rules":["com","co.uk","*.example","!city.example"],"domain":"shop.city.example"}"##)?;
//! let result = suffix_match(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""example""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub rules: Vec<String>,
    pub domain: String,
}

/// Matches a supplied ASCII rule list with exact, wildcard and exception entries and the implicit star rule.
pub fn suffix_match(input: &Input) -> Result<String, &'static str> {
    let domain = input.domain.trim_end_matches('.').to_ascii_lowercase();
    let valid = |s: &str| {
        !s.is_empty()
            && s.split('.')
                .all(|l| !l.is_empty() && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
    };
    if !valid(&domain) {
        return Err("invalid ASCII domain");
    }
    let labels: Vec<_> = domain.split('.').collect();
    let mut length = 1;
    let mut exception = None;
    for rule in &input.rules {
        let rule = rule.to_ascii_lowercase();
        let (wild, ex, tail) = if let Some(v) = rule.strip_prefix("*.") {
            (true, false, v)
        } else if let Some(v) = rule.strip_prefix('!') {
            (false, true, v)
        } else {
            (false, false, rule.as_str())
        };
        if !valid(tail) {
            return Err("invalid suffix rule");
        }
        let parts: Vec<_> = tail.split('.').collect();
        if labels.ends_with(&parts) {
            let n = parts.len();
            if ex && n > 1 {
                exception = Some(n - 1);
            } else if !wild || labels.len() > n {
                length = length.max(n + usize::from(wild));
            }
        }
    }
    Ok(labels[labels.len() - exception.unwrap_or(length)..].join("."))
}
