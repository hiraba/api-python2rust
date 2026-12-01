//! Measure insertion and deletion distance.
//!
//! ```rust
//! use rapidfuzz_indel_distance::{indel_distance, Input};
//! let input: Input = serde_json::from_str(r##"{"left":"kitten","right":"sitting"}"##)?;
//! let result = indel_distance(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"5"##)?;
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

/// Computes the minimum insertion/deletion count over Unicode code points, for up to 16 million code-point pairs.
pub fn indel_distance(input: &Input) -> Result<usize, &'static str> {
    let mut a: Vec<_> = input.left.chars().collect();
    let mut b: Vec<_> = input.right.chars().collect();
    if a.len() < b.len() {
        std::mem::swap(&mut a, &mut b);
    }
    if a.len().saturating_mul(b.len()) > 16_000_000 {
        return Err("input too large");
    }
    let mut row = vec![0; b.len() + 1];
    for x in &a {
        let mut prev = 0;
        for (j, y) in b.iter().enumerate() {
            let old = row[j + 1];
            row[j + 1] = if x == y { prev + 1 } else { row[j].max(old) };
            prev = old;
        }
    }
    Ok(a.len() + b.len() - 2 * row[b.len()])
}
