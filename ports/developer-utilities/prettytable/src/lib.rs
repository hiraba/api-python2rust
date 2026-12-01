//! Export a table to CSV.
//!
//! ```rust
//! use prettytable_csv_export::{csv_export, Input};
//! let input: Input = serde_json::from_str(r##"{"headers":["Item","Note"],"rows":[["tea","iced, \"cold\""]]}"##)?;
//! let result = csv_export(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""Item,Note\r\ntea,\"iced, \"\"cold\"\"\"\r\n""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

/// Includes the supplied column names and emits CRLF records with standard CSV quoting.
pub fn csv_export(input: &Input) -> Result<String, &'static str> {
    use std::collections::BTreeSet;
    if input.headers.is_empty()
        || input.headers.iter().collect::<BTreeSet<_>>().len() != input.headers.len()
    {
        return Err("expected unique headers");
    }
    let mut out = String::new();
    for row in std::iter::once(&input.headers).chain(&input.rows) {
        if row.len() != input.headers.len() {
            return Err("row width mismatch");
        }
        for (i, s) in row.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            if s.contains([',', '"', '\r', '\n']) || (row.len() == 1 && s.is_empty()) {
                out.push('"');
                out.push_str(&s.replace('"', "\"\""));
                out.push('"');
            } else {
                out.push_str(s);
            }
        }
        out.push_str("\r\n");
    }
    Ok(out)
}
