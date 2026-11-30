//! Trace a tree path through its common ancestor.
//!
//! ```rust
//! use anytree_walk::{walk, Input};
//! let input: Input = serde_json::from_str(r#"{"parents":{"root":null,"a":"root","b":"root","c":"b"},"start":"a","end":"c"}"#)?;
//! let result = walk(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[["a"],"root",["b","c"]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

use std::collections::{BTreeMap, HashSet};
pub type Parents = BTreeMap<String, Option<String>>;
fn ancestors(parents: &Parents, start: &str) -> Result<Vec<String>, &'static str> {
    let mut seen = HashSet::new();
    let mut path = Vec::new();
    let mut name = start;
    loop {
        if !seen.insert(name) {
            return Err("Cycle in parent links");
        }
        path.push(name.to_owned());
        match parents.get(name) {
            Some(Some(p)) => name = p,
            Some(None) => return Ok(path),
            None => return Err("Unknown node"),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub parents: Parents,
    pub start: String,
    pub end: String,
}

/// Supply node-to-parent links with null for roots. Returns [upward nodes, common ancestor, downward nodes]. Both endpoints must have acyclic paths to the same root.
pub fn walk(input: &Input) -> Result<(Vec<String>, String, Vec<String>), &'static str> {
    let a = ancestors(&input.parents, &input.start)?;
    let b = ancestors(&input.parents, &input.end)?;
    let shared = a
        .iter()
        .rev()
        .zip(b.iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    if shared == 0 {
        return Err("Nodes have different roots");
    }
    let up = a.len() - shared;
    let down = b.len() - shared;
    Ok((
        a[..up].to_vec(),
        a[up].clone(),
        b[..down].iter().rev().cloned().collect(),
    ))
}
