//! Render Markdown ATX headings.
//!
//! ```rust
//! use markdown2_atx_render::{atx_render, Input};
//! let input: Input = serde_json::from_str(r##"{"source":"# Tea & Milk\n\n### 紅茶"}"##)?;
//! let result = atx_render(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""<h1>Tea &amp; Milk</h1>\n\n<h3>紅茶</h3>\n""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub source: String,
}

/// Renders single-line headings with one to six hashes, a space, and plain text made of letters, numbers, spaces or ampersands.
pub fn atx_render(input: &Input) -> Result<String, &'static str> {
    let mut blocks = Vec::new();
    for line in input.source.lines().filter(|l| !l.trim().is_empty()) {
        let n = line.bytes().take_while(|&c| c == b'#').count();
        if !(1..=6).contains(&n) {
            return Err("expected an ATX heading");
        }
        let title = line[n..].strip_prefix(' ').ok_or("missing space")?.trim();
        if title.is_empty()
            || !title
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '&'))
        {
            return Err("expected plain heading text");
        }
        blocks.push(format!("<h{n}>{}</h{n}>", title.replace('&', "&amp;")));
    }
    if blocks.is_empty() {
        return Err("expected a heading");
    }
    Ok(blocks.join("\n\n") + "\n")
}
