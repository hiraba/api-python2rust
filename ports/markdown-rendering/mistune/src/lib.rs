//! Render paragraphs, headings, emphasis and code as HTML using a CommonMark parser.
//!
//! ```rust
//! use mistune_blocks::{render, Input};
//! let input: Input = serde_json::from_str(r###"{"text":"# Notes\n\nA **bold** word."}"###)?;
//! let result = render(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use pulldown_cmark::{Event, Parser, Tag, html};
use serde::Deserialize;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
}
pub fn render(i: &Input) -> Result<String, &'static str> {
    if i.text.len() > 64 * 1024 {
        return Err("Markdown input exceeds 64 KiB");
    }
    let events: Vec<_> = Parser::new(&i.text).collect();
    for ev in &events {
        if matches!(ev,Event::Start(tag) if !matches!(tag,Tag::Paragraph|Tag::Heading{..}|Tag::Emphasis|Tag::Strong|Tag::CodeBlock(_)))
            || matches!(ev, Event::Html(_) | Event::InlineHtml(_) | Event::Rule)
        {
            return Err("Outside the supported Markdown block and inline forms");
        }
    }
    let mut html = String::new();
    html::push_html(&mut html, events.into_iter());
    Ok(html)
}
