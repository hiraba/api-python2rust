//! Build treatment contrast matrices.
//!
//! ```rust
//! use patsy_treatment::{treatment, Input};
//! let input: Input = serde_json::from_str(r##"{"levels":["red","green","blue"],"reference":1}"##)?;
//! let result = treatment(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[[[1,0],[0,0],[0,1]],["[T.red]","[T.blue]"]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub levels: Vec<String>,
    pub reference: usize,
}

/// Uses ordered string levels and a zero-based reference index. Returns the integer design matrix and column suffixes for up to 512 levels.
pub fn treatment(input: &Input) -> Result<(Vec<Vec<u8>>, Vec<String>), &'static str> {
    let n = input.levels.len();
    if input.reference >= n || n > 512 {
        return Err("expected up to 512 levels and a valid reference");
    }
    let cols: Vec<_> = (0..n).filter(|&i| i != input.reference).collect();
    let matrix = (0..n)
        .map(|r| cols.iter().map(|&c| u8::from(r == c)).collect())
        .collect();
    let labels = cols
        .iter()
        .map(|&i| format!("[T.{}]", input.levels[i]))
        .collect();
    Ok((matrix, labels))
}
