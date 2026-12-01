//! Serialize a flat XML record.
//!
//! ```rust
//! use dicttoxml_record_xml::{record_xml, Input};
//! let input: Input = serde_json::from_str(r##"{"items":[["tea","緑茶"],["note","A & B"]]}"##)?;
//! let result = record_xml(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""<?xml version=\"1.0\" encoding=\"UTF-8\" ?><record><tea>緑茶</tea><note>A &amp; B</note></record>""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub items: Vec<[String; 2]>,
}

/// Uses an ordered list of ASCII element names and text values, a record root and no type attributes.
pub fn record_xml(input: &Input) -> Result<String, &'static str> {
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\" ?><record>");
    let mut seen = std::collections::BTreeSet::new();
    for [k, v] in &input.items {
        if !k.starts_with(|c: char| c.is_ascii_alphabetic())
            || !k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            || !seen.insert(k)
        {
            return Err("invalid XML key");
        }
        let escaped = v
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&apos;");
        out.push_str(&format!("<{k}>{escaped}</{k}>"));
    }
    out.push_str("</record>");
    Ok(out)
}
