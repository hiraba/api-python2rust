//! Segment joined English words.
//!
//! ```rust
//! use wordninja_segment_words::{segment_words, Input};
//! let input: Input = serde_json::from_str(r##"{"vocabulary":["green","tea","hot","a"],"text":"HotGreenTea"}"##)?;
//! let result = segment_words(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["Hot","Green","Tea"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub vocabulary: Vec<String>,
    pub text: String,
}

/// Uses a supplied ranked lowercase vocabulary and the upstream dynamic-programming cost. Accepts ASCII alphabetic input and returns original casing.
pub fn segment_words(input: &Input) -> Result<Vec<String>, &'static str> {
    let words = &input.vocabulary;
    if words.len() < 2
        || input.text.len() > 8192
        || !input.text.bytes().all(|c| c.is_ascii_alphabetic())
    {
        return Err("invalid vocabulary or text");
    }
    let mut costs = std::collections::BTreeMap::new();
    let mut longest = 0;
    for (i, w) in words.iter().enumerate() {
        if w.is_empty() || w.len() > 128 || !w.bytes().all(|b| b.is_ascii_lowercase()) {
            return Err("expected lowercase words up to 128 letters");
        }
        longest = longest.max(w.len());
        costs.insert(
            w.as_str(),
            ((i + 1) as f64 * (words.len() as f64).ln()).ln(),
        );
    }
    let s = input.text.to_ascii_lowercase();
    let mut best = vec![0.; s.len() + 1];
    let mut lengths = vec![1; s.len() + 1];
    for i in 1..=s.len() {
        let mut cost = f64::INFINITY;
        for n in 1..=longest.min(i) {
            let trial = best[i - n] + costs.get(&s[i - n..i]).copied().unwrap_or(f64::INFINITY);
            if trial < cost {
                cost = trial;
                lengths[i] = n;
            }
        }
        best[i] = cost;
    }
    let mut parts = Vec::new();
    let mut i = s.len();
    while i > 0 {
        let n = lengths[i];
        parts.push(input.text[i - n..i].to_owned());
        i -= n;
    }
    parts.reverse();
    Ok(parts)
}
