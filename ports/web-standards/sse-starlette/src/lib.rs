//! Serialize server-sent events.
//!
//! ```rust
//! use sse_starlette_encode_event::{encode_event, Input};
//! let input: Input = serde_json::from_str(r##"{"id":"7","event":"message","data":"hello\nworld"}"##)?;
//! let result = encode_event(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""id: 7\r\nevent: message\r\ndata: hello\r\ndata: world\r\n\r\n""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub data: Option<String>,
    pub event: Option<String>,
    pub id: Option<String>,
    pub comment: Option<String>,
    pub retry: Option<u64>,
}

/// Supports event, id, multiline comment and data, and integer retry fields using CRLF delimiters.
pub fn encode_event(input: &Input) -> Result<String, &'static str> {
    let mut out = String::new();
    let mut line = |name: &str, value: &str| {
        out.push_str(name);
        out.push_str(": ");
        out.push_str(value);
        out.push_str("\r\n");
    };
    if let Some(s) = &input.comment {
        for v in s.replace("\r\n", "\n").replace('\r', "\n").split('\n') {
            line("", v);
        }
    }
    for (name, s) in [("id", &input.id), ("event", &input.event)] {
        if let Some(v) = s {
            line(name, &v.replace(['\r', '\n'], ""));
        }
    }
    if let Some(s) = &input.data {
        for v in s.replace("\r\n", "\n").replace('\r', "\n").split('\n') {
            line("data", v);
        }
    }
    if let Some(n) = input.retry {
        line("retry", &n.to_string());
    }
    out.push_str("\r\n");
    Ok(out)
}
