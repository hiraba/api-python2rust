//! Build pip project-index locations.
//!
//! ```rust
//! use pip_index_locations::{index_locations, Input};
//! let input: Input = serde_json::from_str(r##"{"project":"Example_Pkg","indexes":["https://pypi.org/simple"]}"##)?;
//! let result = index_locations(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["https://pypi.org/simple/example-pkg/"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub project: String,
    pub indexes: Vec<String>,
}

/// Canonicalizes ASCII distribution names and joins them to each supplied index base in order. Supply HTTP(S) index URLs without a query or fragment.
pub fn index_locations(input: &Input) -> Result<Vec<String>, &'static str> {
    let project = &input.project;
    if !project.starts_with(|c: char| c.is_ascii_alphanumeric())
        || !project.ends_with(|c: char| c.is_ascii_alphanumeric())
    {
        return Err("invalid distribution name");
    }
    let mut name = String::new();
    for b in project.bytes() {
        match b {
            b'_' | b'.' | b'-' => {
                if !name.ends_with('-') {
                    name.push('-');
                }
            }
            _ if b.is_ascii_alphanumeric() => name.push(char::from(b.to_ascii_lowercase())),
            _ => return Err("invalid distribution name"),
        }
    }
    input
        .indexes
        .iter()
        .map(|url| {
            if !(url.starts_with("https://") || url.starts_with("http://"))
                || url.contains(['?', '#'])
            {
                return Err("expected a plain HTTP index URL");
            }
            let separator = if url.ends_with('/') { "" } else { "/" };
            Ok(format!("{url}{separator}{name}/"))
        })
        .collect()
}
