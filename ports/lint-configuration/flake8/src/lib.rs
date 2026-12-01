//! Parse per-file lint exclusions.
//!
//! ```rust
//! use flake8_file_codes::{file_codes, Input};
//! let input: Input = serde_json::from_str(r##"{"text":"tests/*.py: E501, F401\n__init__.py: F401"}"##)?;
//! let result = file_codes(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[["tests/*.py",["E501","F401"]],["__init__.py",["F401"]]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
}

/// Supports one file pattern per line followed by a colon and comma-separated uppercase rule codes.
pub fn file_codes(input: &Input) -> Result<Vec<(String, Vec<String>)>, &'static str> {
    let mut mappings = Vec::new();
    for line in input.text.lines().map(str::trim).filter(|s| !s.is_empty()) {
        let (path, values) = line.split_once(':').ok_or("missing colon")?;
        let path = path.trim();
        if path.is_empty() || path.contains([',', ' ']) {
            return Err("expected one file pattern");
        }
        let mut codes = Vec::new();
        for code in values.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            let n = code.bytes().take_while(u8::is_ascii_uppercase).count();
            if n == 0 || !code[n..].bytes().all(|b| b.is_ascii_digit()) {
                return Err("invalid rule code");
            }
            codes.push(code.to_owned());
        }
        if codes.is_empty() {
            return Err("expected rule code");
        }
        mappings.push((path.to_owned(), codes));
    }
    Ok(mappings)
}
