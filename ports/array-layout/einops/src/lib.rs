//! Extract flattened rectangular image patches.
//!
//! ```rust
//! use einops_patches::{patches, Input};
//! let input: Input = serde_json::from_str(r#"{"matrix":[[1,2,3,4],[5,6,7,8]],"height":2,"width":2}"#)?;
//! let result = patches(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#"[[1,2,5,6],[3,4,7,8]]"#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub matrix: Vec<Vec<serde_json::Value>>,
    pub height: usize,
    pub width: usize,
}

/// Implements '(h p) (w q) -> (h w) (p q)' for rectangular JSON matrices with positive, evenly dividing patch sizes.
pub fn patches(input: &Input) -> Result<Vec<Vec<serde_json::Value>>, &'static str> {
    let columns = input
        .matrix
        .first()
        .ok_or("Expected a nonempty matrix")?
        .len();
    if columns == 0
        || input.height == 0
        || input.width == 0
        || !input.matrix.len().is_multiple_of(input.height)
        || !columns.is_multiple_of(input.width)
        || input.matrix.iter().any(|r| r.len() != columns)
    {
        return Err("Matrix shape must be divisible by the patch shape");
    }
    let mut result = Vec::new();
    for band in input.matrix.chunks_exact(input.height) {
        for x in (0..columns).step_by(input.width) {
            let patch = band
                .iter()
                .flat_map(|row| row[x..x + input.width].iter().cloned())
                .collect();
            result.push(patch);
        }
    }
    Ok(result)
}
