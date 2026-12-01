//! Normalize simple BibTeX author names.
//!
//! ```rust
//! use bibtexparser_author_names::{author_names, Input};
//! let input: Input = serde_json::from_str(r##"{"names":["Ada Lovelace","Hopper, Grace Brewster"]}"##)?;
//! let result = author_names(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["Lovelace, Ada","Hopper, Grace Brewster"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub names: Vec<String>,
}

/// Handles alphabetic given and family names with optional single comma. Braced names, suffixes and surname particles are outside the supported grammar.
pub fn author_names(input: &Input) -> Result<Vec<String>, &'static str> {
    let mut out = Vec::new();
    for name in &input.names {
        let s = name.trim();
        if s.is_empty() {
            continue;
        }
        if !s
            .bytes()
            .all(|b| b.is_ascii_alphabetic() || b == b' ' || b == b',')
            || s.matches(',').count() > 1
        {
            return Err("unsupported name");
        }
        let (last, first) = if let Some((l, f)) = s.split_once(',') {
            (l.trim(), f.split_whitespace().collect::<Vec<_>>())
        } else {
            let mut v: Vec<_> = s.split_whitespace().collect();
            (v.pop().ok_or("empty name")?, v)
        };
        if last.is_empty()
            || matches!(last, "jnr" | "jr" | "junior")
            || first
                .iter()
                .any(|x| matches!(*x, "ben" | "van" | "der" | "de" | "la" | "le"))
        {
            return Err("unsupported name component");
        }
        out.push(format!("{last}, {}", first.join(" ")));
    }
    Ok(out)
}
