//! Score fuzzy string similarity.
//!
//! ```rust
//! use fuzzywuzzy_ratio::{ratio, Input};
//! let input: Input = serde_json::from_str(r##"{"left":"python","right":"typhon"}"##)?;
//! let result = ratio(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"67"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub left: String,
    pub right: String,
}

/// Uses the standard-library SequenceMatcher backend for up to 128 Unicode code points per input and returns an integer score from 0 to 100.
pub fn ratio(input: &Input) -> Result<u32, &'static str> {
    let left: Vec<_> = input.left.chars().collect();
    let right: Vec<_> = input.right.chars().collect();
    if left.len().max(right.len()) > 128 {
        return Err("maximum length is 128 characters");
    }
    if left == right {
        return Ok(100);
    }
    let mut pending = vec![(0, left.len(), 0, right.len())];
    let mut matches = 0;
    while let Some((a0, a1, b0, b1)) = pending.pop() {
        let mut best = (0, 0, 0);
        let mut previous = vec![0; b1 - b0 + 1];
        for (a, c) in left.iter().enumerate().take(a1).skip(a0) {
            let mut diagonal = 0;
            for (j, d) in right[b0..b1].iter().enumerate() {
                let old = previous[j + 1];
                let count = if c == d { diagonal + 1 } else { 0 };
                previous[j + 1] = count;
                diagonal = old;
                if count > best.2 {
                    best = (a + 1 - count, b0 + j + 1 - count, count);
                }
            }
        }
        let (a, b, n) = best;
        if n > 0 {
            matches += n;
            if a0 < a && b0 < b {
                pending.push((a0, a, b0, b));
            }
            if a + n < a1 && b + n < b1 {
                pending.push((a + n, a1, b + n, b1));
            }
        }
    }
    Ok(
        (100.0 * (2.0 * matches as f64 / (left.len() + right.len()) as f64)).round_ties_even()
            as u32,
    )
}
