//! Flatten ragged integer lists.
//!
//! ```rust
//! use awkward_flatten_lists::{flatten_lists, Input};
//! let input: Input = serde_json::from_str(r##"{"rows":[[1,null],null,[],[2,3]]}"##)?;
//! let result = flatten_lists(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[1,null,2,3]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub rows: Vec<Option<Vec<Option<i64>>>>,
}

/// Flattens axis 1, dropping missing lists and retaining missing elements inside present lists.
pub fn flatten_lists(input: &Input) -> Result<Vec<Option<i64>>, &'static str> {
    Ok(input.rows.iter().flatten().flatten().copied().collect())
}
