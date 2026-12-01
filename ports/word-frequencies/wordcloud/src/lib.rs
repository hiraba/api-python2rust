//! Count word frequencies with canonical capitalization.
//!
//! ```rust
//! use wordcloud_frequencies::{word_counts, Input};
//! let input: Input = serde_json::from_str(r##"{"words":["Rust","rust","Rust","ports"]}"##)?;
//! let result = word_counts(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"{"Rust":3,"ports":1}"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub words: Vec<String>,
}

/// Counts ASCII tokens with normalize_plurals disabled. The first spelling wins ties for most frequent capitalization.
pub fn word_counts(
    input: &Input,
) -> Result<std::collections::BTreeMap<String, usize>, &'static str> {
    use std::collections::{BTreeMap, HashMap};
    let mut groups: HashMap<String, HashMap<&str, (usize, usize)>> = HashMap::new();
    for (index, word) in input.words.iter().enumerate() {
        if !word.is_ascii() {
            return Err("expected ASCII tokens");
        }
        let variants = groups.entry(word.to_ascii_lowercase()).or_default();
        variants.entry(word).or_insert((0, index)).0 += 1;
    }
    let mut counts = BTreeMap::new();
    for variants in groups.values() {
        let total = variants.values().map(|&(count, _)| count).sum();
        if let Some((&name, _)) = variants
            .iter()
            .max_by_key(|(_, (count, index))| (*count, std::cmp::Reverse(*index)))
        {
            counts.insert(name.to_owned(), total);
        }
    }
    Ok(counts)
}
