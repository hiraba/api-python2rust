//! Replace a URL path suffix.
//!
//! ```rust
//! use yarl_path_suffix::{with_suffix, Input};
//! let input: Input = serde_json::from_str(r#"{"url":"/data/report.tar.gz?rev=2#top","suffix":".xz","keep_query":true,"keep_fragment":false}"#)?;
//! let result = with_suffix(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""/data/report.tar.xz?rev=2""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub url: String,
    pub suffix: String,
    pub keep_query: bool,
    pub keep_fragment: bool,
}

/// Accepts encoded absolute paths (no scheme or authority), with an optional query and fragment. Suffixes are empty or start with a dot followed by unreserved ASCII characters. Query and fragment retention are independent.
pub fn with_suffix(input: &Input) -> Result<String, &'static str> {
    let (before, fragment) = input.url.split_once('#').unwrap_or((&input.url, ""));
    let (path, query) = before.split_once('?').unwrap_or((before, ""));
    if !path.starts_with('/')
        || path.starts_with("//")
        || !input.url.is_ascii()
        || input.url.bytes().any(|b| b <= 32 || b == 127)
    {
        return Err("Expected encoded absolute path");
    }
    let (parent, name) = path.rsplit_once('/').unwrap();
    if name.is_empty() || name == "." || name == ".." {
        return Err("Path has no file name");
    }
    let ext = &input.suffix;
    if !ext.is_empty()
        && (!ext.starts_with('.')
            || ext.len() == 1
            || !ext
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b".-_~".contains(&b)))
    {
        return Err("Unsupported suffix");
    }
    let cut = name
        .rfind('.')
        .filter(|&i| i > 0 && i < name.len() - 1)
        .unwrap_or(name.len());
    let file = format!("{}{ext}", &name[..cut]);
    if matches!(file.as_str(), "." | "..") {
        return Err("Invalid resulting file name");
    }
    let mut out = format!("{parent}/{file}");
    if input.keep_query && !query.is_empty() {
        out.push('?');
        out.push_str(query);
    }
    if input.keep_fragment && !fragment.is_empty() {
        out.push('#');
        out.push_str(fragment);
    }
    Ok(out)
}
