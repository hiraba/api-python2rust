//! Parse MIME header parameters.
//!
//! ```rust
//! use python_multipart_header_options::{header_options, Input};
//! let input: Input = serde_json::from_str(r##"{"header":"text/plain; charset=\"UTF-8\"; x=\"a;b\""}"##)?;
//! let result = header_options(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["text/plain",{"charset":"UTF-8","x":"a;b"}]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub header: String,
}

/// Handles ASCII media types and semicolon-separated token or quoted parameters, including quoted semicolons.
pub fn header_options(
    input: &Input,
) -> Result<(String, std::collections::BTreeMap<String, String>), &'static str> {
    let mut parts = Vec::new();
    let mut buf = String::new();
    let (mut quoted, mut escaped) = (false, false);
    if !input.header.is_ascii() {
        return Err("expected ASCII header");
    }
    for c in input.header.chars() {
        if escaped {
            buf.push(c);
            escaped = false;
        } else if quoted && c == '\\' {
            escaped = true;
        } else if c == '"' {
            quoted = !quoted;
        } else if c == ';' && !quoted {
            parts.push(std::mem::take(&mut buf));
        } else {
            buf.push(c);
        }
    }
    if quoted || escaped {
        return Err("unclosed quote");
    }
    parts.push(buf);
    let mut iter = parts.into_iter();
    let media = iter.next().unwrap().trim().to_ascii_lowercase();
    if !media.contains('/') {
        return Err("expected a media type");
    }
    let mut params = std::collections::BTreeMap::new();
    for item in iter {
        let (k, v) = item.split_once('=').ok_or("expected name=value")?;
        let key = k.trim().to_ascii_lowercase();
        if key.is_empty() || !key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-') {
            return Err("invalid parameter name");
        }
        params.insert(key, v.trim().to_string());
    }
    Ok((media, params))
}
