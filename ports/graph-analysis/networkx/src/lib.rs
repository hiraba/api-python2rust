//! Connected components of undirected graphs with string node identifiers.
//!
//! ```rust
//! use networkx_components::{connected_components, Input};
//! let graph = Input { nodes: vec!["C".into()], edges: vec![["A".into(), "B".into()]] };
//! assert_eq!(connected_components(&graph), [vec!["A", "B"], vec!["C"]]);
//! ```
use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    #[serde(default)]
    pub nodes: Vec<String>,
    pub edges: Vec<[String; 2]>,
}

pub fn connected_components(input: &Input) -> Vec<Vec<String>> {
    let mut neighbors = BTreeMap::<&str, Vec<&str>>::new();
    for node in &input.nodes {
        neighbors.entry(node).or_default();
    }
    for [a, b] in &input.edges {
        neighbors.entry(a).or_default().push(b);
        neighbors.entry(b).or_default().push(a);
    }
    let mut seen = HashSet::new();
    let mut components = Vec::new();
    for &start in neighbors.keys() {
        if !seen.insert(start) {
            continue;
        }
        let mut stack = vec![start];
        let mut component = Vec::new();
        while let Some(node) = stack.pop() {
            component.push(node.to_owned());
            for &next in &neighbors[node] {
                if seen.insert(next) {
                    stack.push(next)
                }
            }
        }
        component.sort_unstable();
        components.push(component);
    }
    components
}
