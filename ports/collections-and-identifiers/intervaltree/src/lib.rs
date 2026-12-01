//! Query labelled half-open intervals.
//!
//! ```rust
//! use intervaltree_overlap_query::{overlap_query, Input};
//! let input: Input = serde_json::from_str(r##"{"intervals":[[0,3,"A"],[2,5,"B"],[5,9,"C"]],"query":[3,6]}"##)?;
//! let result = overlap_query(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[[2,5,"B"],[5,9,"C"]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub intervals: Vec<(i64, i64, String)>,
    pub query: [i64; 2],
}

/// Returns sorted, unique (start, end, label) triples intersecting the query range.
pub fn overlap_query(input: &Input) -> Result<Vec<(i64, i64, String)>, &'static str> {
    let [a, b] = input.query;
    let mut out = std::collections::BTreeSet::new();
    for item in &input.intervals {
        if item.0 >= item.1 {
            return Err("empty source interval");
        }
        if a < b && item.0 < b && a < item.1 {
            out.insert(item.clone());
        }
    }
    Ok(out.into_iter().collect())
}
