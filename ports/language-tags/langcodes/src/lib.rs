//! Standardize language, script and region tags.
//!
//! ```rust
//! use langcodes_standard_tag::{standard_tag, Input};
//! let input: Input = serde_json::from_str(r##"{"tag":"EN_latn_us"}"##)?;
//! let result = standard_tag(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""en-US""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

include!("aliases.rs");
fn lookup<'a>(map: &[(&'static str, &'static str)], s: &'a str) -> &'a str {
    map.binary_search_by_key(&s, |&(k, _)| k)
        .map(|i| map[i].1)
        .unwrap_or(s)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub tag: String,
}

/// Accepts two-letter language tags with optional script and alpha or numeric region. Canonical forms use the pinned upstream aliases and suppress-script rules.
pub fn standard_tag(input: &Input) -> Result<String, &'static str> {
    let parts: Vec<_> = input.tag.split(['-', '_']).collect();
    let language = parts[0].to_ascii_lowercase();
    let letters = |s: &str| s.bytes().all(|b| b.is_ascii_alphabetic());
    if language.len() != 2 || !letters(&language) {
        return Err("expected a two-letter language");
    }
    let mut i = 1;
    let mut script = None;
    if let Some(s) = parts.get(i).filter(|s| s.len() == 4 && letters(s)) {
        let mut t = s.to_ascii_lowercase();
        t[..1].make_ascii_uppercase();
        if t == "Qaai" {
            t = "Zinh".into();
        }
        script = Some(t);
        i += 1;
    }
    let mut region = None;
    if let Some(s) = parts.get(i) {
        if !(s.len() == 2 && letters(s) || s.len() == 3 && s.bytes().all(|c| c.is_ascii_digit())) {
            return Err("invalid region");
        }
        region = Some(s.to_ascii_uppercase());
        i += 1;
    }
    if i != parts.len() {
        return Err("unexpected subtag");
    }
    let alias = lookup(LANG, &language);
    let (base, default_script) = alias.split_once('-').unwrap_or((alias, ""));
    let script = script.as_deref().unwrap_or(default_script);
    let mut result = base.to_owned();
    if !script.is_empty() && SUPPRESS.binary_search(&(base, script)).is_err() {
        result.push('-');
        result.push_str(script);
    }
    if let Some(r) = region {
        result.push('-');
        result.push_str(lookup(REGION, &r));
    }
    Ok(result)
}
