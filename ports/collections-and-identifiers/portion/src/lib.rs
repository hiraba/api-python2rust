//! Union half-open intervals.
//!
//! ```rust
//! use portion_interval_union::{interval_union, Input};
//! let input: Input = serde_json::from_str(r##"{"intervals":[[5,8],[1,4],[4,6],[10,12]]}"##)?;
//! let result = interval_union(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[[1,8],[10,12]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub intervals: Vec<[i64; 2]>,
}

/// Combines overlapping or touching integer intervals, discarding empty intervals and returning sorted disjoint bounds.
pub fn interval_union(input: &Input) -> Result<Vec<[i64; 2]>, &'static str> {
    let mut ranges = input.intervals.clone();
    ranges.sort_unstable();
    let mut out: Vec<[i64; 2]> = Vec::new();
    for [l, r] in ranges {
        if l >= r {
            continue;
        }
        if let Some(last) = out.last_mut()
            && l <= last[1]
        {
            last[1] = last[1].max(r);
        } else {
            out.push([l, r]);
        }
    }
    Ok(out)
}
