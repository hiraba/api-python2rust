//! Resolve overlapping token spans longest first.
//!
//! ```rust
//! use spacy_filter_spans::{filter_spans, Input};
//! let input: Input = serde_json::from_str(r#"{"spans":[[0,2],[1,4],[4,5],[0,1]]}"#)?;
//! let result = filter_spans(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[[0,1],[1,4],[4,5]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub spans: Vec<(usize, usize)>,
}

/// Zero-based, nonempty half-open token intervals. Longer spans win and equally long spans prefer the earlier start. The result is in document order.
pub fn filter_spans(input: &Input) -> Result<Vec<(usize, usize)>, &'static str> {
    let mut candidates = input.spans.clone();
    if candidates.iter().any(|(s, e)| s >= e) {
        return Err("Expected nonempty half-open intervals");
    }
    candidates.sort_by_key(|&(s, e)| (std::cmp::Reverse(e - s), s));
    let mut kept = std::collections::BTreeMap::new();
    for (s, e) in candidates {
        if kept.range(..e).next_back().is_some_and(|(_, end)| *end > s) {
            continue;
        }
        kept.insert(s, e);
    }
    Ok(kept.into_iter().collect())
}
