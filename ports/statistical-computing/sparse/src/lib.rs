//! Coalesce coordinate-format sparse entries.
//!
//! ```rust
//! use sparse_coalesce_coordinates::{coalesce_coordinates, Input};
//! let input: Input = serde_json::from_str(r##"{"shape":[3,4],"entries":[[2,3,1],[0,2,5],[2,3,-1],[0,2,4]]}"##)?;
//! let result = coalesce_coordinates(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[[0,2,9]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub shape: [usize; 2],
    pub entries: Vec<(usize, usize, i64)>,
}

/// Combines integer entries at identical 2D coordinates and prunes zeros, returning row-sorted coordinate/value triples.
pub fn coalesce_coordinates(input: &Input) -> Result<Vec<(usize, usize, i64)>, &'static str> {
    let mut values = std::collections::BTreeMap::new();
    for &(r, c, v) in &input.entries {
        if r >= input.shape[0] || c >= input.shape[1] {
            return Err("coordinate outside shape");
        }
        let n = values.entry((r, c)).or_insert(0i64);
        *n = n.checked_add(v).ok_or("integer sum overflow")?;
    }
    Ok(values
        .into_iter()
        .filter(|(_, v)| *v != 0)
        .map(|((r, c), v)| (r, c, v))
        .collect())
}
