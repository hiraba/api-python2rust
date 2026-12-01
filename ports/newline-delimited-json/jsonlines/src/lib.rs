//! Read newline-delimited JSON records.
//!
//! ```rust
//! use jsonlines_read::{read_records, Input};
//! let input: Input = serde_json::from_str(r##"{"text":"{\"id\":1}\n{\"id\":2}\n","allow_null":false,"skip_invalid":false}"##)?;
//! let result = read_records(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[{"id":1},{"id":2}]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
    pub allow_null: bool,
    pub skip_invalid: bool,
}

/// Returns JSON values from LF or CRLF records. Options allow null records or skip invalid lines. Numbers must be representable by serde_json.
pub fn read_records(input: &Input) -> Result<Vec<serde_json::Value>, &'static str> {
    let mut result = Vec::new();
    for line in input.text.split_terminator('\n') {
        let line = line.strip_prefix(['\u{feff}', '\u{001e}']).unwrap_or(line);
        match serde_json::from_str::<serde_json::Value>(line) {
            Ok(value) if input.allow_null || !value.is_null() => result.push(value),
            _ if input.skip_invalid => {}
            _ => return Err("invalid JSON record"),
        }
    }
    Ok(result)
}
