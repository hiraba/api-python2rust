//! Minify CSS length declarations.
//!
//! ```rust
//! use csscompressor_compact_lengths::{compact_lengths, Input};
//! let input: Input = serde_json::from_str(r##"{"selector":"article","declarations":[["width",320],["margin",0]]}"##)?;
//! let result = compact_lengths(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""article{width:320px;margin:0}""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub selector: String,
    pub declarations: Vec<(String, u32)>,
}

/// Compacts a simple tag rule containing width, height, padding or margin declarations with a single nonnegative integer px value; zero loses its unit.
pub fn compact_lengths(input: &Input) -> Result<String, &'static str> {
    if input.selector.is_empty() || !input.selector.bytes().all(|c| c.is_ascii_lowercase()) {
        return Err("expected a tag selector");
    }
    let mut values = Vec::new();
    for (k, n) in &input.declarations {
        if !matches!(k.as_str(), "width" | "height" | "padding" | "margin") {
            return Err("unsupported property");
        }
        values.push(format!("{k}:{n}{}", if *n == 0 { "" } else { "px" }));
    }
    Ok(if values.is_empty() {
        String::new()
    } else {
        format!("{}{{{}}}", input.selector, values.join(";"))
    })
}
