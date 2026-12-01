//! Generate unique Markdown heading anchors.
//!
//! ```rust
//! use markdown_heading_ids::{heading_ids, Input};
//! let input: Input = serde_json::from_str(r##"{"headings":["Café au lait","Café au lait","Rust & Python"]}"##)?;
//! let result = heading_ids(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["cafe-au-lait","cafe-au-lait_1","rust-python"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn space(c: char) -> bool {
    c.is_ascii_whitespace() || matches!(c, '\u{b}' | '\u{1c}'..='\u{1f}')
}
fn increment(n: &str) -> String {
    let mut digits = n.trim_start_matches('0').as_bytes().to_vec();
    for d in digits.iter_mut().rev() {
        if *d < b'9' {
            *d += 1;
            return String::from_utf8(digits).unwrap();
        }
        *d = b'0';
    }
    digits.insert(0, b'1');
    String::from_utf8(digits).unwrap()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub headings: Vec<String>,
}

/// Applies ASCII slugification with a hyphen separator, then resolves collisions in heading order, including empty slugs and existing numeric suffixes.
pub fn heading_ids(input: &Input) -> Result<Vec<String>, &'static str> {
    use std::collections::{HashMap, HashSet};
    use unicode_normalization::UnicodeNormalization;
    let mut used = HashSet::new();
    let mut next: HashMap<String, String> = HashMap::new();
    let mut anchors = Vec::new();
    for title in &input.headings {
        let filtered: String = title
            .nfkd()
            .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-') || space(*c))
            .map(|c| c.to_ascii_lowercase())
            .collect();
        let mut slug = String::new();
        for c in filtered.trim_matches(space).chars() {
            if space(c) || c == '-' {
                if !slug.ends_with('-') {
                    slug.push('-');
                }
            } else {
                slug.push(c);
            }
        }
        if slug.is_empty() || used.contains(&slug) {
            let (base, number) = slug
                .rsplit_once('_')
                .filter(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
                .unwrap_or((&slug, "0"));
            let mut suffix = if number == "0" {
                next.get(base).cloned().unwrap_or_else(|| "1".into())
            } else {
                increment(number)
            };
            loop {
                let candidate = format!("{base}_{suffix}");
                if !used.contains(&candidate) {
                    if number == "0" {
                        next.insert(base.to_owned(), increment(&suffix));
                    }
                    slug = candidate;
                    break;
                }
                suffix = increment(&suffix);
            }
        }
        used.insert(slug.clone());
        anchors.push(slug);
    }
    Ok(anchors)
}
