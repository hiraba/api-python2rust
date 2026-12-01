//! Convert simple HTML paragraphs to Markdown.
//!
//! ```rust
//! use html2text_paragraph_markdown::{paragraph_markdown, Input};
//! let input: Input = serde_json::from_str(r##"{"html":"<p>Tea <strong>now</strong>.</p><p>More <em>tea</em>.</p>"}"##)?;
//! let result = paragraph_markdown(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""Tea **now**.\n\nMore _tea_.\n""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub html: String,
}

/// Accepts p, em, strong and br elements with plain inline text and XML-compatible entities. Wrapping is disabled.
pub fn paragraph_markdown(input: &Input) -> Result<String, &'static str> {
    let wrapped = format!("<root>{}</root>", input.html);
    let doc =
        roxmltree::Document::parse(&wrapped).map_err(|_| "expected well-formed paragraphs")?;
    let mut blocks = Vec::new();
    for p in doc.root_element().children() {
        if p.is_text() && p.text().unwrap_or("").trim().is_empty() {
            continue;
        }
        if !p.has_tag_name("p") {
            return Err("expected a paragraph");
        }
        let mut out = String::new();
        for n in p.children() {
            if n.is_text() {
                out.push_str(n.text().unwrap_or(""));
            } else if n.has_tag_name("br") {
                out.push_str("  \n");
            } else {
                let delim = if n.has_tag_name("strong") {
                    "**"
                } else if n.has_tag_name("em") {
                    "_"
                } else {
                    return Err("unsupported inline node");
                };
                if n.children().any(|v| v.is_element()) {
                    return Err("expected plain inline text");
                }
                out.push_str(delim);
                out.push_str(n.text().unwrap_or(""));
                out.push_str(delim);
            }
        }
        blocks.push(out);
    }
    Ok(blocks.join("\n\n").trim_end().to_owned() + "\n")
}
