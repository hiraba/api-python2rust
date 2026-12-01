//! Structure pairs as typed integer tuples.
//!
//! ```rust
//! use cattrs_typed_pairs::{typed_pairs, Input};
//! let input: Input = serde_json::from_str(r##"{"pairs":[["2",3],["-8","+9"]]}"##)?;
//! let result = typed_pairs(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[[2,3],[-8,9]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub pairs: Vec<[serde_json::Value; 2]>,
}

/// Structures pairs of signed 64-bit integers or decimal integer strings into list[tuple[int,int]].
pub fn typed_pairs(input: &Input) -> Result<Vec<[i64; 2]>, &'static str> {
    fn integer(v: &serde_json::Value) -> Result<i64, &'static str> {
        v.as_i64()
            .or_else(|| v.as_str()?.trim().parse().ok())
            .ok_or("expected a decimal integer fitting i64")
    }
    input
        .pairs
        .iter()
        .map(|[a, b]| Ok([integer(a)?, integer(b)?]))
        .collect()
}
