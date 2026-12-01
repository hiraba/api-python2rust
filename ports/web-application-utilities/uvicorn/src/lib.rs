//! Render an ASGI request target for access logs.
//!
//! ```rust
//! use uvicorn_request_target::{request_target, Input};
//! let input: Input = serde_json::from_str(r##"{"raw_path":[47,116,101,97],"query":"q=\"hot\""}"##)?;
//! let result = request_target(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""/tea?q=%22hot%22""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub raw_path: Vec<u8>,
    pub query: String,
}

/// Decodes the raw path as Latin-1, attaches the ASCII query and escapes double quotes.
pub fn request_target(input: &Input) -> Result<String, &'static str> {
    if !input.query.is_ascii() {
        return Err("expected ASCII query");
    }
    let mut s: String = input.raw_path.iter().map(|&b| char::from(b)).collect();
    if !input.query.is_empty() {
        s.push('?');
        s.push_str(&input.query);
    }
    Ok(s.replace('"', "%22"))
}
