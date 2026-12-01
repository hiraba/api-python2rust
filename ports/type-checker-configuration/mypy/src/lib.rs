//! Extract file-level mypy directives with line numbers.
//!
//! ```rust
//! use mypy_file_directives::{file_directives, Input};
//! let input: Input = serde_json::from_str(r##"{"source":"# mypy: strict\nx = 1\n# mypy: warn-unused-ignores"}"##)?;
//! let result = file_directives(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[[1,"strict"],[3,"warn-unused-ignores"]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub source: String,
}

/// Recognizes the exact column-zero prefix and preserves directive text and one-based line numbers.
pub fn file_directives(input: &Input) -> Result<Vec<(usize, String)>, &'static str> {
    Ok(input
        .source
        .split('\n')
        .enumerate()
        .filter_map(|(i, s)| s.strip_prefix("# mypy: ").map(|v| (i + 1, v.to_owned())))
        .collect())
}
