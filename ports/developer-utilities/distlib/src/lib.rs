//! Quote executable paths for script headers.
//!
//! ```rust
//! use distlib_quote_executable::{quote_executable, Input};
//! let input: Input = serde_json::from_str(r##"{"path":"/usr/bin/env /my tools/python"}"##)?;
//! let result = quote_executable(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""/usr/bin/env \"/my tools/python\"""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub path: String,
}

/// Handles paths containing spaces and the /usr/bin/env prefix.
pub fn quote_executable(input: &Input) -> Result<String, &'static str> {
    let s = &input.path;
    let (prefix, exe) = s
        .strip_prefix("/usr/bin/env ")
        .map_or(("", s.as_str()), |v| ("/usr/bin/env ", v));
    if exe.contains(' ') && !exe.starts_with('"') {
        Ok(format!("{prefix}\"{exe}\""))
    } else {
        Ok(s.clone())
    }
}
