//! Select an ordered range including duplicate values.
//!
//! ```rust
//! use sortedcontainers_irange::{irange, Input};
//! let input: Input = serde_json::from_str(r#"{"values":[4,2,1,2,3],"minimum":2,"maximum":4,"inclusive":[true,false],"reverse":false}"#)?;
//! let result = irange(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[2,2,3]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub values: Vec<i64>,
    pub minimum: Option<i64>,
    pub maximum: Option<i64>,
    pub inclusive: [bool; 2],
    pub reverse: bool,
}

/// Sorts i64 values, selects independent inclusive or exclusive bounds, and supports reverse traversal. Null bounds are open-ended.
pub fn irange(input: &Input) -> Result<Vec<i64>, &'static str> {
    let mut values = input.values.clone();
    values.sort_unstable();
    let from = input.minimum.map_or(0, |lo| {
        values.partition_point(|&v| v < lo || (!input.inclusive[0] && v == lo))
    });
    let end = input.maximum.map_or(values.len(), |hi| {
        values.partition_point(|&v| v < hi || (input.inclusive[1] && v == hi))
    });
    let mut out = values[from.min(end)..end].to_vec();
    if input.reverse {
        out.reverse();
    }
    Ok(out)
}
