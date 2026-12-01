//! Select subscribers for a named sender.
//!
//! ```rust
//! use blinker_subscribers::{subscribers, Input};
//! let input: Input = serde_json::from_str(r##"{"subscriptions":[["log",null],["save","editor"],["save",null],["backup","clock"]],"sender":"editor"}"##)?;
//! let result = subscribers(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["log","save"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub subscriptions: Vec<(String, Option<String>)>,
    pub sender: String,
}

/// Each subscription supplies a receiver name and a sender name or null for ANY. Returns unique matching receiver names in sorted order.
pub fn subscribers(input: &Input) -> Result<Vec<String>, &'static str> {
    let names: std::collections::BTreeSet<_> = input
        .subscriptions
        .iter()
        .filter(|(_, sender)| sender.as_ref().is_none_or(|s| s == &input.sender))
        .map(|(name, _)| name.clone())
        .collect();
    Ok(names.into_iter().collect())
}
