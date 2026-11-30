//! Plan regular chunks for multidimensional arrays.
//!
//! ```rust
//! use dask_chunks::{normalize_chunks, Input};
//! let input: Input = serde_json::from_str(r#"{"shape":[7,4],"chunks":[3,-1]}"#)?;
//! let result = normalize_chunks(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#"[[3,3,1],[4]]"#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub shape: Vec<usize>,
    pub chunks: Vec<i64>,
}

/// One integer chunk size per dimension. Positive sizes split the axis, -1 keeps the entire axis. The result may contain up to one million sizes.
pub fn normalize_chunks(input: &Input) -> Result<Vec<Vec<usize>>, &'static str> {
    if input.shape.len() != input.chunks.len() {
        return Err("Shape and chunks must have equal rank");
    }
    let mut budget: usize = 1_000_000;
    let mut result = Vec::new();
    for (&size, &requested) in input.shape.iter().zip(&input.chunks) {
        let chunk = match requested {
            -1 => size.max(1),
            x if x > 0 => usize::try_from(x).map_err(|_| "Chunk size exceeds platform limits")?,
            _ => return Err("Expected positive chunk size or -1"),
        };
        let count = size.div_ceil(chunk).max(1);
        budget = budget.checked_sub(count).ok_or("Too many chunks")?;
        let mut axis = vec![chunk; count];
        axis[count - 1] = size - (count - 1) * chunk;
        result.push(axis);
    }
    Ok(result)
}
