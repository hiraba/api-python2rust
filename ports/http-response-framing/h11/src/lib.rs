//! Encode a chunked HTTP/1.1 response.
//!
//! ```rust
//! use h11_chunked_response::{chunked_response, Input};
//! let input: Input = serde_json::from_str(r##"{"chunks":["hello","猫"]}"##)?;
//! let result = chunked_response(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""HTTP/1.1 200 \r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n3\r\n猫\r\n0\r\n\r\n""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub chunks: Vec<String>,
}

/// Serializes a status-200 reply to an HTTP/1.1 GET with ordered UTF-8 chunks and an empty trailer.
pub fn chunked_response(input: &Input) -> Result<String, &'static str> {
    use std::fmt::Write;
    let mut body = String::from("HTTP/1.1 200 \r\nTransfer-Encoding: chunked\r\n\r\n");
    for s in &input.chunks {
        if !s.is_empty() {
            write!(body, "{:x}\r\n{}\r\n", s.len(), s).unwrap();
        }
    }
    body.push_str("0\r\n\r\n");
    Ok(body)
}
