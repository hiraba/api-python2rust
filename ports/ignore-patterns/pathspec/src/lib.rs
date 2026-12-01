//! Match basename ignore rules against file paths.
//!
//! ```rust
//! use pathspec_ignore::{match_paths, Input};
//! let input: Input = serde_json::from_str(r##"{"patterns":["*.log","!keep.log","build/"],"paths":["a/debug.log","keep.log","build/app","src/main.rs"]}"##)?;
//! let result = match_paths(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[true,false,true,false]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub patterns: Vec<String>,
    pub paths: Vec<String>,
}

/// Supports ordered basename rules with literals, *, ?, leading negation and a trailing directory slash. Paths are relative POSIX file paths. The last matching rule wins.
pub fn match_paths(input: &Input) -> Result<Vec<bool>, &'static str> {
    let mut rules = Vec::new();
    for line in &input.patterns {
        let (positive, p) = line
            .strip_prefix('!')
            .map_or((true, line.as_str()), |p| (false, p));
        let dir = p.ends_with('/');
        let p = p.strip_suffix('/').unwrap_or(p);
        if p.is_empty()
            || p.contains("**")
            || !p
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_.-*?".contains(&b))
        {
            return Err("unsupported basename pattern");
        }
        let expr = regex::escape(p).replace(r"\*", ".*").replace(r"\?", ".");
        let rx = regex::RegexBuilder::new(&format!("^{expr}$"))
            .dot_matches_new_line(true)
            .build()
            .map_err(|_| "invalid pattern")?;
        rules.push((positive, dir, rx));
    }
    let mut matches = Vec::new();
    for path in &input.paths {
        let parts: Vec<_> = path.split('/').collect();
        if parts
            .iter()
            .any(|s| s.is_empty() || matches!(*s, "." | "..") || s.contains('\\'))
        {
            return Err("expected relative file paths");
        }
        let mut excluded = false;
        for (positive, dir, rx) in &rules {
            let count = parts.len() - usize::from(*dir);
            if parts[..count].iter().any(|p| rx.is_match(p)) {
                excluded = *positive;
            }
        }
        matches.push(excluded);
    }
    Ok(matches)
}
