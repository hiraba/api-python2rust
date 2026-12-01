//! Read RSS item titles and links.
//!
//! ```rust
//! use feedparser_rss_items::{rss_items, Input};
//! let input: Input = serde_json::from_str(r##"{"xml":"<rss version=\"2.0\"><channel><item><title>Tea &amp; milk</title><link>https://example.org/a</link></item></channel></rss>"}"##)?;
//! let result = rss_items(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[["Tea & milk","https://example.org/a"]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub xml: String,
}

/// Item title and link, in feed order. Either field may be missing.
pub type RssItem = (Option<String>, Option<String>);

/// Reads RSS 2.0 channels with plain item titles and absolute links. Missing fields are returned as null.
pub fn rss_items(input: &Input) -> Result<Vec<RssItem>, &'static str> {
    let doc = roxmltree::Document::parse(&input.xml).map_err(|_| "invalid XML")?;
    let root = doc.root_element();
    let channel = root
        .children()
        .find(|n| n.has_tag_name("channel"))
        .filter(|_| root.has_tag_name("rss"))
        .ok_or("expected RSS channel")?;
    let mut result = Vec::new();
    for item in channel.children().filter(|n| n.has_tag_name("item")) {
        let field = |name: &str| {
            item.children()
                .find(|n| n.has_tag_name(name))
                .map(|n| n.text().unwrap_or("").trim().to_string())
        };
        let link = field("link");
        if link
            .as_ref()
            .is_some_and(|s| !s.starts_with("https://") && !s.starts_with("http://"))
        {
            return Err("expected an absolute HTTP link");
        }
        result.push((field("title"), link));
    }
    Ok(result)
}
