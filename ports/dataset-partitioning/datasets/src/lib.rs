//! Select contiguous or interleaved dataset rows.
//!
//! ```rust
//! use datasets_shard::{shard, Input};
//! let input: Input = serde_json::from_str(r#"{"rows":[0,1,2,3,4,5,6],"count":3,"index":1,"contiguous":true}"#)?;
//! let result = shard(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[3,4]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub rows: Vec<serde_json::Value>,
    pub count: usize,
    pub index: usize,
    pub contiguous: bool,
}

/// Selects one shard from a JSON row array by zero-based index. Supply between one and the number of rows for the shard count.
pub fn shard(input: &Input) -> Result<Vec<serde_json::Value>, &'static str> {
    let n = input.rows.len();
    if input.count == 0 || input.count > n || input.index >= input.count {
        return Err("Invalid shard count or index");
    }
    if !input.contiguous {
        return Ok(input
            .rows
            .iter()
            .skip(input.index)
            .step_by(input.count)
            .cloned()
            .collect());
    }
    let width = n / input.count;
    let extra = n % input.count;
    let start = input.index * width + input.index.min(extra);
    let end = start + width + usize::from(input.index < extra);
    Ok(input.rows[start..end].to_vec())
}
