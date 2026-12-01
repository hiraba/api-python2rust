//! Derive CLI command names.
//!
//! ```rust
//! use typer_command_name::{command_name, Input};
//! let input: Input = serde_json::from_str(r##"{"name":"Build_HTTP_Server"}"##)?;
//! let result = command_name(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""build-http-server""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub name: String,
}

/// Converts underscores to hyphens and lowercases ASCII function names.
pub fn command_name(input: &Input) -> Result<String, &'static str> {
    if !input.name.is_ascii() {
        return Err("expected an ASCII name");
    }
    Ok(input.name.to_ascii_lowercase().replace('_', "-"))
}
