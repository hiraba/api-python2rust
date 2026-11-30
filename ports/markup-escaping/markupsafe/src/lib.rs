//! MarkupSafe's escaping rules for ordinary strings.
//!
//! ```rust
//! use markupsafe_escape::{escape, Input};
//! let input: Input = serde_json::from_str(r###"{"text":"<a title=\"A&B\">"}"###)?;
//! let result = escape(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
}
pub fn escape(input: &Input) -> Result<String, &'static str> {
    let mut out = String::with_capacity(input.text.len());
    for c in input.text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&#34;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    Ok(out)
}
