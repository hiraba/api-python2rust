//! Parse Google-style parameter documentation.
//!
//! ```rust
//! use docstring_google_args::{google_args, Input};
//! let input: Input = serde_json::from_str(r##"{"text":"Load a file.\n\nArgs:\n    path (str): Input path.\n    mode: Open mode."}"##)?;
//! let result = google_args(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["Load a file.",[["path","str","Input path."],["mode",null,"Open mode."]]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

pub type Parameter = (String, Option<String>, String);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
}

/// Accepts a one-line summary and an optional Args section with one typed or untyped parameter per line.
pub fn google_args(input: &Input) -> Result<(String, Vec<Parameter>), &'static str> {
    let mut lines = input.text.trim().lines();
    let summary = lines.next().ok_or("expected a summary")?.trim().to_owned();
    let mut params = Vec::new();
    let mut args = false;
    for line in lines {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if !args && line == "Args:" {
            args = true;
            continue;
        }
        if !args {
            return Err("expected Args:");
        }
        let (key, desc) = line.split_once(':').ok_or("missing parameter separator")?;
        let (name, typ) = if let Some((n, t)) = key.trim().split_once(" (") {
            (
                n,
                Some(t.strip_suffix(')').ok_or("invalid type")?.to_owned()),
            )
        } else {
            (key.trim(), None)
        };
        if name.is_empty() || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
            return Err("invalid parameter name");
        }
        params.push((name.to_owned(), typ, desc.trim().to_owned()));
    }
    Ok((summary, params))
}
