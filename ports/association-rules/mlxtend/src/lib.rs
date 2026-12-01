//! Find frequent itemsets in transactions.
//!
//! ```rust
//! use mlxtend_frequent_itemsets::{frequent_itemsets, Input};
//! let input: Input = serde_json::from_str(r##"{"transactions":[["tea","milk"],["tea"],["milk"]],"min_support":0.5,"max_size":2}"##)?;
//! let result = frequent_itemsets(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[[["milk"],0.6666666666666666],[["tea"],0.6666666666666666]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub transactions: Vec<Vec<String>>,
    pub min_support: f64,
    pub max_size: usize,
}

/// Enumerates frequent itemsets through the requested size using support-based pruning. Accepts up to 16 distinct items and nonempty transaction lists.
pub fn frequent_itemsets(input: &Input) -> Result<Vec<(Vec<String>, f64)>, &'static str> {
    use std::collections::BTreeSet;
    let items: Vec<_> = input
        .transactions
        .iter()
        .flatten()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    if items.len() > 16
        || input.transactions.is_empty()
        || !(input.min_support > 0.0 && input.min_support <= 1.0)
        || input.max_size == 0
    {
        return Err("invalid support, size or transactions");
    }
    let baskets: Vec<u32> = input
        .transactions
        .iter()
        .map(|row| {
            row.iter()
                .fold(0, |set, k| set | (1 << items.binary_search(&k).unwrap()))
        })
        .collect();
    let mut found = Vec::new();
    let mut level = vec![(0u32, 0usize, Vec::<String>::new())];
    for _ in 0..input.max_size.min(items.len()) {
        let mut next = Vec::new();
        for (mask, start, keys) in level {
            for (j, key) in items.iter().enumerate().skip(start) {
                let candidate = mask | (1 << j);
                let support = baskets
                    .iter()
                    .filter(|&&b| b & candidate == candidate)
                    .count() as f64
                    / baskets.len() as f64;
                if support >= input.min_support {
                    let mut names = keys.clone();
                    names.push((*key).clone());
                    found.push((names.clone(), support));
                    next.push((candidate, j + 1, names));
                }
            }
        }
        level = next;
    }
    Ok(found)
}
