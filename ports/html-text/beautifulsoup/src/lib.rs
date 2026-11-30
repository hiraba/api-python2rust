//! Text extraction for UTF-8 HTML documents using HTML5 tree construction.
//!
//! ```rust
//! use beautifulsoup_text::{get_text, Input};
//! let document = Input { html: "<p>long <b>weekend</b></p>".into(), separator: " ".into(), strip: true };
//! assert_eq!(get_text(&document)?, "long weekend");
//! # Ok::<(), &'static str>(())
//! ```
use html5ever::{ParseOpts, parse_document, tendril::TendrilSink, tree_builder::TreeBuilderOpts};
use scraper::{Html, html::HtmlTreeSink};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub html: String,
    #[serde(default)]
    pub separator: String,
    #[serde(default)]
    pub strip: bool,
}
pub fn get_text(input: &Input) -> Result<String, &'static str> {
    if input.html.len() > 65536 {
        return Err("HTML input exceeds 64 KiB");
    }
    let options = ParseOpts {
        tree_builder: TreeBuilderOpts {
            scripting_enabled: false,
            ..Default::default()
        },
        ..Default::default()
    };
    let document =
        parse_document(HtmlTreeSink::new(Html::new_document()), options).one(input.html.as_str());
    let mut joined = String::new();
    for text in document.root_element().text() {
        let text = if input.strip {
            text.trim_matches(|c: char| c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c))
        } else {
            text
        };
        if text.is_empty() {
            continue;
        }
        let separator = if joined.is_empty() {
            ""
        } else {
            input.separator.as_str()
        };
        if joined.len() + separator.len() + text.len() > 4 * 1024 * 1024 {
            return Err("Output text exceeds 4 MiB");
        }
        joined.push_str(separator);
        joined.push_str(text);
    }
    Ok(joined)
}
