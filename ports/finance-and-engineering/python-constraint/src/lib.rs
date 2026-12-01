//! Enumerate all-different assignments.
//!
//! ```rust
//! use python_constraint_distinct_assignments::{distinct_assignments, Input};
//! let input: Input = serde_json::from_str(r##"{"domains":[[1,2],[1,2],[2,3]]}"##)?;
//! let result = distinct_assignments(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[[1,2,3],[2,1,3]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn solve(domains: &[Vec<i64>], partial: &mut Vec<i64>, out: &mut Vec<Vec<i64>>) {
    if let Some((head, tail)) = domains.split_first() {
        for &v in head {
            if !partial.contains(&v) {
                partial.push(v);
                solve(tail, partial, out);
                partial.pop();
            }
        }
    } else {
        out.push(partial.clone());
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub domains: Vec<Vec<i64>>,
}

/// Takes one integer domain per variable and returns lexicographically sorted assignments. Supports up to ten variables and 100,000 candidate combinations.
pub fn distinct_assignments(input: &Input) -> Result<Vec<Vec<i64>>, &'static str> {
    if input.domains.is_empty() || input.domains.len() > 10 {
        return Err("expected one to ten domains");
    }
    let mut domains = input.domains.clone();
    let mut count = 1usize;
    for d in &mut domains {
        d.sort_unstable();
        d.dedup();
        count = count.saturating_mul(d.len());
        if d.is_empty() || count > 100000 {
            return Err("empty or oversized domain product");
        }
    }
    let mut out = Vec::new();
    solve(&domains, &mut Vec::new(), &mut out);
    Ok(out)
}
