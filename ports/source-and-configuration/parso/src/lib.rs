//! Split Python source into physical lines.
//!
//! ```rust
//! use parso_source_lines::{source_lines, Input};
//! let input: Input = serde_json::from_str(r##"{"source":"a\r\nb\fc\n","keepends":true}"##)?;
//! let result = source_lines(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["a\r\n","b\fc\n",""]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub source: String,
    pub keepends: bool,
}

/// Supports optional line endings and retains the final empty line. Form feeds are preserved.
pub fn source_lines(input: &Input) -> Result<Vec<String>, &'static str> {
    let s = &input.source;
    let b = s.as_bytes();
    let (mut i, mut start) = (0, 0);
    let mut lines = Vec::new();
    while i < b.len() {
        if matches!(b[i], b'\n' | b'\r') {
            let end = i;
            i += 1;
            if b[end] == b'\r' && b.get(i) == Some(&b'\n') {
                i += 1;
            }
            lines.push(s[start..if input.keepends { i } else { end }].to_owned());
            start = i;
        } else {
            i += 1;
        }
    }
    lines.push(s[start..].to_owned());
    Ok(lines)
}
