//! Map CAN FD payload sizes to data length codes.
//!
//! ```rust
//! use python_can_fd_lengths::{fd_lengths, Input};
//! let input: Input = serde_json::from_str(r##"{"lengths":[0,8,9,13,63]}"##)?;
//! let result = fd_lengths(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[[0,0],[8,8],[9,12],[10,16],[15,64]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub lengths: Vec<u8>,
}

/// Returns the smallest DLC and its wire payload capacity for each length from zero through 64 bytes.
pub fn fd_lengths(input: &Input) -> Result<Vec<(usize, u8)>, &'static str> {
    let sizes = [0, 1, 2, 3, 4, 5, 6, 7, 8, 12, 16, 20, 24, 32, 48, 64];
    input
        .lengths
        .iter()
        .map(|n| {
            let i = sizes.partition_point(|v| v < n);
            sizes
                .get(i)
                .map(|&v| (i, v))
                .ok_or("payload exceeds 64 bytes")
        })
        .collect()
}
