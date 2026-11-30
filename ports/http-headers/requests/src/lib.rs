//! Parse conventional Link headers using Requests' parameter and delimiter rules.
//!
//! ```rust
//! use requests_links::{parse_header_links, Input};
//! let input: Input = serde_json::from_str(r###"{"header":"<page2>; rel=\"next\", <page1>; rel=\"prev\""}"###)?;
//! let result = parse_header_links(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use regex::Regex;
use serde::Deserialize;
use std::{collections::BTreeMap, sync::LazyLock};
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub header: String,
}
pub fn parse_header_links(input: &Input) -> Result<Vec<BTreeMap<String, String>>, &'static str> {
    static SEP: LazyLock<Regex> = LazyLock::new(|| Regex::new(", *<").unwrap());
    let trim = [' ', '\'', '"'];
    let header = input.header.trim_matches(trim);
    if header.is_empty() {
        return Ok(vec![]);
    }
    let mut links = Vec::new();
    for part in SEP.split(header) {
        let mut fields = part.split(';');
        let url = fields
            .next()
            .unwrap_or_default()
            .trim_matches(['<', '>', ' ', '\'', '"']);
        let mut link = BTreeMap::from([("url".into(), url.into())]);
        for field in fields {
            let Some((key, value)) = field.split_once('=') else {
                break;
            };
            if value.contains('=') {
                break;
            }
            link.insert(
                key.trim_matches(trim).into(),
                value.trim_matches(trim).into(),
            );
        }
        links.push(link);
    }
    Ok(links)
}
