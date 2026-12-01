//! Measure graph partition modularity.
//!
//! ```rust
//! use louvain_modularity::{modularity, Input};
//! let input: Input = serde_json::from_str(r##"{"communities":["a","a","b","b"],"edges":[[0,1,2],[1,2,1],[2,3,2]]}"##)?;
//! let result = modularity(&input)?;
//! assert!((result - 0.30000000000000004).abs() < 1e-10);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub communities: Vec<String>,
    pub edges: Vec<(usize, usize, f64)>,
}

/// Scores undirected graphs with finite positive edge weights, self-loops and one community label per vertex. Each unordered edge must occur once.
pub fn modularity(input: &Input) -> Result<f64, &'static str> {
    use std::collections::{BTreeMap, BTreeSet};
    let mut stats: BTreeMap<&str, (f64, f64)> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let mut total = 0.0;
    for &(a, b, weight) in &input.edges {
        let left = input.communities.get(a).ok_or("unknown vertex")?;
        let right = input.communities.get(b).ok_or("unknown vertex")?;
        if !weight.is_finite() || weight <= 0.0 || !seen.insert((a.min(b), a.max(b))) {
            return Err("expected unique positive-weight edges");
        }
        total += weight;
        let entry = stats.entry(left).or_default();
        entry.0 += weight;
        if left == right {
            entry.1 += weight;
        }
        stats.entry(right).or_default().0 += weight;
    }
    if total == 0.0 || !(2.0 * total).is_finite() {
        return Err("expected finite positive total edge weight");
    }
    Ok(stats
        .values()
        .map(|&(degree, inside)| inside / total - (degree / (2.0 * total)).powi(2))
        .sum())
}
