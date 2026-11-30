//! HTTPX groups repeated keys in order of first appearance.
//!
//! ```rust
//! use httpx_query::{multi_items, Input};
//! let input: Input = serde_json::from_str(r###"{"query":"tag=a&x=1&tag=b"}"###)?;
//! let result = multi_items(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;
use std::collections::HashMap;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub query: String,
}
pub fn multi_items(input: &Input) -> Result<Vec<(String, String)>, &'static str> {
    let mut positions = HashMap::<String, usize>::new();
    let mut groups = Vec::<(String, Vec<String>)>::new();
    let mut output_bytes = 0usize;
    for (key, value) in form_urlencoded::parse(input.query.as_bytes()) {
        output_bytes += key.len() + value.len();
        if output_bytes > 2 * 1024 * 1024 {
            return Err("Decoded query exceeds 2 MiB");
        }
        let pos = *positions.entry(key.to_string()).or_insert_with(|| {
            groups.push((key.into_owned(), Vec::new()));
            groups.len() - 1
        });
        groups[pos].1.push(value.into_owned());
    }
    Ok(groups
        .into_iter()
        .flat_map(|(key, values)| values.into_iter().map(move |v| (key.clone(), v)))
        .collect())
}
