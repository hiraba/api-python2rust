//! Keep or remove URL query parameters.
//!
//! ```rust
//! use w3lib_query_cleaner::{clean, Input};
//! let input: Input = serde_json::from_str(r#"{"url":"/search?lang=ja&q=a&q=b#top","keys":["q"],"remove":false,"unique":false,"keep_fragment":true}"#)?;
//! let result = clean(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""/search?q=a&q=b#top""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub url: String,
    pub keys: Vec<String>,
    pub remove: bool,
    pub unique: bool,
    pub keep_fragment: bool,
}

/// Operates on raw keys with & and = separators, preserving encoded text and pair order. Configure duplicate and fragment handling.
pub fn clean(input: &Input) -> Result<String, &'static str> {
    use std::collections::HashSet;
    let (url, fragment) = input.url.split_once('#').unwrap_or((&input.url, ""));
    let (base, query) = url.split_once('?').unwrap_or((url, ""));
    let keys: HashSet<_> = input.keys.iter().map(String::as_str).collect();
    let mut seen = HashSet::new();
    let pairs: Vec<_> = query
        .split('&')
        .filter(|s| !s.is_empty())
        .filter(|pair| {
            let key = pair.split_once('=').map_or(*pair, |(k, _)| k);
            (keys.contains(key) != input.remove) && (!input.unique || seen.insert(key))
        })
        .collect();
    let mut out = base.to_owned();
    if !pairs.is_empty() {
        out.push('?');
        out.push_str(&pairs.join("&"));
    }
    if input.keep_fragment && !fragment.is_empty() {
        out.push('#');
        out.push_str(fragment);
    }
    Ok(out)
}
