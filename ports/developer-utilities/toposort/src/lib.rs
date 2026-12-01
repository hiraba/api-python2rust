//! Group tasks by dependency level.
//!
//! ```rust
//! use toposort_dependency_layers::{dependency_layers, Input};
//! let input: Input = serde_json::from_str(r##"{"graph":{"ship":["build","test"],"test":["build"],"build":["src"]}}"##)?;
//! let result = dependency_layers(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[["src"],["build"],["test"],["ship"]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub graph: std::collections::BTreeMap<String, Vec<String>>,
}

/// Accepts a string-keyed dependency graph, sorts each layer and detects cycles. Self-dependencies are ignored as upstream does.
pub fn dependency_layers(input: &Input) -> Result<Vec<Vec<String>>, &'static str> {
    use std::collections::{BTreeMap, BTreeSet};
    let mut pending = BTreeMap::new();
    let mut children: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (k, v) in &input.graph {
        let deps: BTreeSet<_> = v.iter().filter(|x| *x != k).collect();
        pending.insert(k.as_str(), deps.len());
        for d in deps {
            pending.entry(d.as_str()).or_insert(0);
            children.entry(d).or_default().push(k);
        }
    }
    let mut ready: Vec<_> = pending
        .iter()
        .filter(|(_, v)| **v == 0)
        .map(|(&k, _)| k)
        .collect();
    let mut result = Vec::new();
    let mut visited = 0;
    while !ready.is_empty() {
        visited += ready.len();
        let mut next = Vec::new();
        for &k in &ready {
            for &child in children.get(k).into_iter().flatten() {
                let d = pending.get_mut(child).unwrap();
                *d -= 1;
                if *d == 0 {
                    next.push(child);
                }
            }
        }
        result.push(ready.iter().map(|s| s.to_string()).collect());
        next.sort_unstable();
        ready = next;
    }
    if visited != pending.len() {
        return Err("cyclic dependencies");
    }
    Ok(result)
}
