//! Enumerate paths from a tree root to its leaves.
//!
//! ```rust
//! use treelib_leaf_paths::{leaf_paths, Input};
//! let input: Input = serde_json::from_str(r##"{"nodes":[["root",null],["a","root"],["b","root"],["c","a"]]}"##)?;
//! let result = leaf_paths(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[["root","b"],["root","a","c"]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub nodes: Vec<(String, Option<String>)>,
}

/// Accepts (identifier, parent) pairs in insertion order, with a null parent for the root. Preserves leaf insertion order. Supports up to 2048 nodes.
pub fn leaf_paths(input: &Input) -> Result<Vec<Vec<String>>, &'static str> {
    use std::collections::HashMap;
    if input.nodes.len() > 2048 {
        return Err("tree exceeds node limit");
    }
    let mut ids = HashMap::new();
    let mut parents = Vec::new();
    let mut leaves = vec![true; input.nodes.len()];
    for (idx, (name, parent)) in input.nodes.iter().enumerate() {
        let p = if let Some(parent) = parent {
            let i = *ids
                .get(parent.as_str())
                .ok_or("parent must precede child")?;
            leaves[i] = false;
            Some(i)
        } else if idx == 0 {
            None
        } else {
            return Err("multiple roots");
        };
        if ids.insert(name.as_str(), idx).is_some() {
            return Err("duplicate identifier");
        }
        parents.push(p);
    }
    let mut output = Vec::new();
    let mut size = 0usize;
    for (i, leaf) in leaves.into_iter().enumerate() {
        if !leaf {
            continue;
        }
        let mut path = Vec::new();
        let mut next = Some(i);
        while let Some(idx) = next {
            let id = &input.nodes[idx].0;
            size = size.saturating_add(id.len() + 4);
            if size > 4_000_000 {
                return Err("expanded paths exceed output limit");
            }
            path.push(id.clone());
            next = parents[idx];
        }
        path.reverse();
        output.push(path);
    }
    Ok(output)
}
