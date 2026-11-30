//! Apply the POSIX Werkzeug filename convention on every platform.
//!
//! ```rust
//! use werkzeug_filename::{secure_filename, Input};
//! let input: Input = serde_json::from_str(r###"{"filename":"résumé final.pdf"}"###)?;
//! let result = secure_filename(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;
use unicode_normalization::UnicodeNormalization;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub filename: String,
}
pub fn secure_filename(input: &Input) -> Result<String, &'static str> {
    let ascii: String = input
        .filename
        .nfkd()
        .filter(char::is_ascii)
        .map(|c| if c == '/' { ' ' } else { c })
        .collect();
    let joined = ascii
        .split(|c: char| c.is_ascii_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c))
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join("_");
    Ok(joined
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || "._-".contains(*c))
        .collect::<String>()
        .trim_matches(['.', '_'])
        .into())
}
