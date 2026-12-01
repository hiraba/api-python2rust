//! Extract labeled spans from BIO and IOBES sequences.
//!
//! ```rust
//! use seqeval_entities::{entities, Input};
//! let input: Input = serde_json::from_str(r##"{"tags":["B-PER","I-PER","O","S-LOC"]}"##)?;
//! let result = entities(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[["PER",0,1],["LOC",3,3]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub tags: Vec<String>,
}

/// Supports O and B/I/E/S-prefixed entity types. Returns (type, start, inclusive end) in sequence order using the default prefix convention.
pub fn entities(input: &Input) -> Result<Vec<(String, usize, usize)>, &'static str> {
    let mut result = Vec::new();
    let mut active: Option<(&str, usize)> = None;
    for (i, tag) in input
        .tags
        .iter()
        .map(String::as_str)
        .chain(std::iter::once("O"))
        .enumerate()
    {
        let (prefix, kind) = if tag == "O" {
            ("O", "")
        } else {
            tag.split_once('-')
                .filter(|(p, k)| matches!(*p, "B" | "I" | "E" | "S") && !k.is_empty())
                .ok_or("invalid BIO/IOBES label")?
        };
        if let Some((previous, start)) = active
            && (matches!(prefix, "O" | "B" | "S") || kind != previous)
        {
            result.push((previous.to_owned(), start, i - 1));
            active = None;
        }
        if prefix != "O" && active.is_none() {
            active = Some((kind, i));
        }
        if matches!(prefix, "S" | "E")
            && let Some((name, start)) = active.take()
        {
            result.push((name.to_owned(), start, i));
        }
    }
    Ok(result)
}
