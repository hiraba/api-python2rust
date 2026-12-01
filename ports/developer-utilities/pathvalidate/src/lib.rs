//! Sanitize Linux file names.
//!
//! ```rust
//! use pathvalidate_clean_posix_name::{clean_posix_name, Input};
//! let input: Input = serde_json::from_str(r##"{"name":"notes/2026.txt"}"##)?;
//! let result = clean_posix_name(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""notes2026.txt""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub name: String,
}

/// Removes slashes and NUL characters and limits the UTF-8 output to 255 bytes. Input must be a relative basename.
pub fn clean_posix_name(input: &Input) -> Result<String, &'static str> {
    if input.name.starts_with('/') {
        return Err("expected relative name");
    }
    let mut s = String::new();
    for c in input
        .name
        .chars()
        .filter(|c| !(matches!(c, '/' | '\u{0}'..='\u{8}' | '\u{e}'..='\u{1f}' | '\u{7f}')))
    {
        if s.len() + c.len_utf8() > 255 {
            break;
        }
        s.push(c);
    }
    Ok(s)
}
