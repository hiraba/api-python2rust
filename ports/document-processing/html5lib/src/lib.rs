//! Serialize HTML5 text and attributes.
//!
//! ```rust
//! use html5lib_serialize_element::{serialize_element, Input};
//! let input: Input = serde_json::from_str(r##"{"tag":"p","attributes":[["title","A & \"B\""]],"text":"tea < milk"}"##)?;
//! let result = serialize_element(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""<p title=\"A &amp; &quot;B&quot;\">tea &lt; milk</p>""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub tag: String,
    pub attributes: Vec<[String; 2]>,
    pub text: String,
}

/// Renders one non-void p, div or span element with ordered attributes, double quotes and a text node.
pub fn serialize_element(input: &Input) -> Result<String, &'static str> {
    let tag = &input.tag;
    if !matches!(tag.as_str(), "p" | "div" | "span") {
        return Err("unsupported tag");
    }
    let mut seen = std::collections::BTreeSet::new();
    let mut out = format!("<{tag}");
    for [k, v] in &input.attributes {
        if k.is_empty()
            || !k.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
            || !seen.insert(k)
        {
            return Err("invalid attribute");
        }
        out.push_str(&format!(
            " {k}=\"{}\"",
            v.replace('&', "&amp;").replace('"', "&quot;")
        ));
    }
    out.push('>');
    out.push_str(
        &input
            .text
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;"),
    );
    out.push_str(&format!("</{tag}>"));
    Ok(out)
}
