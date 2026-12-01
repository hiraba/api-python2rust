//! Resolve default Unix application directories.
//!
//! ```rust
//! use platformdirs_user_paths::{user_paths, Input};
//! let input: Input = serde_json::from_str(r##"{"home":"/home/ada","app":"viewer","version":"2"}"##)?;
//! let result = user_paths(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["/home/ada/.local/share/viewer/2","/home/ada/.config/viewer/2","/home/ada/.cache/viewer/2","/home/ada/.local/state/viewer/2"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub home: String,
    pub app: Option<String>,
    pub version: Option<String>,
}

/// Returns data, config, cache and state paths for an absolute POSIX home with no XDG overrides. App and version are optional single path components.
pub fn user_paths(input: &Input) -> Result<[String; 4], &'static str> {
    if !input.home.starts_with('/') || input.home.contains('\0') {
        return Err("expected an absolute POSIX home");
    }
    let mut suffix = String::new();
    for part in [input.app.as_deref(), input.version.as_deref()] {
        let Some(part) = part.filter(|v| !v.is_empty()) else {
            break;
        };
        if part.contains(['/', '\0']) || matches!(part, "." | "..") {
            return Err("expected a single path component");
        }
        suffix.push('/');
        suffix.push_str(part);
    }
    let home = input.home.trim_end_matches('/');
    Ok([".local/share", ".config", ".cache", ".local/state"]
        .map(|base| format!("{home}/{base}{suffix}")))
}
