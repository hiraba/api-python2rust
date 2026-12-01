//! Render an HTML element.
//!
//! ```rust
//! use dominate_html_element::{html_element, Input};
//! let input: Input = serde_json::from_str(r##"{"tag":"p","attrs":[["title","A&B"]],"text":"Tea < milk"}"##)?;
//! let result = html_element(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""<p title=\"A&amp;B\">Tea &lt; milk</p>""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub tag: String,
    pub attrs: Vec<[String; 2]>,
    pub text: String,
}

/// Renders a p, span, a or div with text and sorted title, id or href attributes.
pub fn html_element(input: &Input) -> Result<String, &'static str> {
    if !matches!(input.tag.as_str(), "p" | "span" | "a" | "div") {
        return Err("unsupported tag");
    }
    let escape = |s: &str| {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    };
    let mut attrs = std::collections::BTreeMap::new();
    for [k, v] in &input.attrs {
        if !matches!(k.as_str(), "title" | "id" | "href") || attrs.insert(k, v).is_some() {
            return Err("invalid attribute");
        }
    }
    let mut out = format!("<{}", input.tag);
    for (k, v) in attrs {
        out.push_str(&format!(" {k}=\"{}\"", escape(v)));
    }
    out.push_str(&format!(">{}</{}>", escape(&input.text), input.tag));
    Ok(out)
}
