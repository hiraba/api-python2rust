//! Order synchronous plugin hook calls.
//!
//! ```rust
//! use pluggy_hook_order::{hook_order, Input};
//! let input: Input = serde_json::from_str(r##"{"plugins":[["base","normal"],["trace","tryfirst"],["audit","trylast"]]}"##)?;
//! let result = hook_order(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["trace","base","audit"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub plugins: Vec<(String, String)>,
}

/// Accepts unique plugin names in registration order with tryfirst, normal or trylast priority and returns the synchronous non-wrapper invocation order.
pub fn hook_order(input: &Input) -> Result<Vec<String>, &'static str> {
    use std::collections::HashSet;
    let mut seen = HashSet::new();
    let mut first = Vec::new();
    let mut normal = Vec::new();
    let mut last = Vec::new();
    for (name, priority) in &input.plugins {
        if name.is_empty() || !seen.insert(name) {
            return Err("expected unique nonempty plugin names");
        }
        match priority.as_str() {
            "tryfirst" => first.push(name.clone()),
            "normal" => normal.push(name.clone()),
            "trylast" => last.push(name.clone()),
            _ => return Err("unknown priority"),
        }
    }
    first.reverse();
    normal.reverse();
    first.extend(normal);
    first.extend(last);
    Ok(first)
}
