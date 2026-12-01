//! Drain an updatable priority queue.
//!
//! ```rust
//! use heapdict_priority_drain::{priority_drain, Input};
//! let input: Input = serde_json::from_str(r##"{"updates":[["upload",5],["fetch",2],["upload",1]]}"##)?;
//! let result = priority_drain(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[["upload",1],["fetch",2]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub updates: Vec<(String, i64)>,
}

/// Applies ordered key/priority assignments then returns items in increasing priority order. Final priorities must be unique.
pub fn priority_drain(input: &Input) -> Result<Vec<(String, i64)>, &'static str> {
    let map: std::collections::BTreeMap<_, _> = input.updates.iter().cloned().collect();
    let mut heap = std::collections::BinaryHeap::new();
    let mut seen = std::collections::BTreeSet::new();
    for (k, v) in map {
        if !seen.insert(v) {
            return Err("final priorities must be unique");
        }
        heap.push(std::cmp::Reverse((v, k)));
    }
    let mut out = Vec::new();
    while let Some(std::cmp::Reverse((v, k))) = heap.pop() {
        out.push((k, v));
    }
    Ok(out)
}
