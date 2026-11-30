//! Sort import names by natural numeric order.
//!
//! ```rust
//! use isort_natural::{natural_sort, Input};
//! let input: Input = serde_json::from_str(r#"{"names":["pkg10","pkg2","pkg01","pkg1"],"reverse":false}"#)?;
//! let result = natural_sort(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["pkg01","pkg1","pkg2","pkg10"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Part<'a> {
    Text(&'a str),
    Number(usize, &'a str),
}
fn sort_key(s: &str) -> Vec<Part<'_>> {
    let mut parts = Vec::new();
    let mut rest = s;
    loop {
        let start = rest
            .find(|c: char| c.is_ascii_digit())
            .unwrap_or(rest.len());
        parts.push(Part::Text(&rest[..start]));
        rest = &rest[start..];
        if rest.is_empty() {
            break;
        }
        let end = rest
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len());
        let digits = rest[..end].trim_start_matches('0');
        parts.push(Part::Number(digits.len(), digits));
        rest = &rest[end..];
    }
    parts
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub names: Vec<String>,
    pub reverse: bool,
}

/// Stable, case-sensitive sorting of ASCII names with numeric runs, optionally reversed. Equal numeric values keep their input order.
pub fn natural_sort(input: &Input) -> Result<Vec<String>, &'static str> {
    if input.names.iter().any(|s| !s.is_ascii()) {
        return Err("Expected ASCII names");
    }
    let mut keyed: Vec<_> = input.names.iter().map(|s| (sort_key(s), s)).collect();
    keyed.sort_by(|(a, _), (b, _)| if input.reverse { b.cmp(a) } else { a.cmp(b) });
    Ok(keyed.into_iter().map(|(_, s)| s.clone()).collect())
}
