//! Split HTTP URLs into transport components.
//!
//! ```rust
//! use httpcore_url_parts::{url_parts, Input};
//! let input: Input = serde_json::from_str(r##"{"url":"https://Example.org:8443/a?q=x#page"}"##)?;
//! let result = url_parts(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["https","example.org",8443,"/a?q=x"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub url: String,
}

/// Handles ASCII HTTP(S) URLs with DNS hostnames, optional numeric ports, paths and queries. Returns scheme, lowercase host, explicit port and request target.
pub fn url_parts(input: &Input) -> Result<serde_json::Value, &'static str> {
    use std::sync::LazyLock;
    static URL: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(
            r"^(https?)://([A-Za-z0-9.-]+)(?::([0-9]+))?(/[^?#]*)?(?:\?([^#]*))?(?:#.*)?$",
        )
        .unwrap()
    });
    if !input.url.is_ascii() || input.url.bytes().any(|b| b <= 32) {
        return Err("unsupported URL");
    }
    let m = URL.captures(&input.url).ok_or("expected HTTP URL")?;
    let port = m
        .get(3)
        .map(|v| v.as_str().parse::<u16>())
        .transpose()
        .map_err(|_| "invalid port")?;
    let mut target = m.get(4).map_or("/", |v| v.as_str()).to_owned();
    if let Some(q) = m.get(5)
        && !q.as_str().is_empty()
    {
        target.push('?');
        target.push_str(q.as_str());
    }
    Ok(serde_json::json!([
        &m[1],
        m[2].to_ascii_lowercase(),
        port,
        target
    ]))
}
