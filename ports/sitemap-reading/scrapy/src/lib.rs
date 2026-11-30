//! Read entries in sitemap and sitemap-index XML.
//!
//! ```rust
//! use scrapy_sitemap::{entries, Input};
//! let input: Input = serde_json::from_str(r#"{"xml":"<urlset><url><loc>https://example.org/</loc><priority>0.5</priority></url></urlset>"}"#)?;
//! let result = entries(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[{"loc":"https://example.org/","priority":"0.5"}]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub xml: String,
}

/// Accepts well-formed urlset and sitemapindex documents without DTDs. Flat entry fields use local element names; alternate links collect href values.
pub fn entries(
    input: &Input,
) -> Result<Vec<serde_json::Map<String, serde_json::Value>>, &'static str> {
    use serde_json::{Map, Value};
    let doc = roxmltree::Document::parse(&input.xml).map_err(|_| "Invalid sitemap XML")?;
    let root = doc.root_element();
    if !matches!(root.tag_name().name(), "urlset" | "sitemapindex") {
        return Err("Unsupported sitemap root");
    }
    let mut entries = Vec::new();
    for entry in root
        .children()
        .filter(|n| n.is_element() && matches!(n.tag_name().name(), "url" | "sitemap"))
    {
        let mut fields = Map::new();
        let mut links = Vec::new();
        for node in entry.children().filter(|n| n.is_element()) {
            let tag = node.tag_name().name();
            if tag == "link" {
                if node.attribute("rel") == Some("alternate")
                    && let Some(href) = node.attribute("href").filter(|s| !s.is_empty())
                {
                    links.push(Value::String(href.into()));
                }
            } else {
                if node.children().any(|n| n.is_element()) {
                    return Err("Expected flat sitemap fields");
                }
                let text: String = node
                    .children()
                    .filter(|n| n.is_text())
                    .filter_map(|n| n.text())
                    .collect();
                fields.insert(tag.into(), Value::String(text.trim().into()));
            }
        }
        if fields.contains_key("loc") {
            if !links.is_empty() {
                fields.insert("alternate".into(), Value::Array(links));
            }
            entries.push(fields);
        }
    }
    Ok(entries)
}
