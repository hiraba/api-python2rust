//! Encode MultiDiscrete actions as one-hot vectors.
//!
//! ```rust
//! use gymnasium_multidiscrete::{flatten_action, Input};
//! let input: Input = serde_json::from_str(r##"{"sizes":[3,2],"action":[2,0]}"##)?;
//! let result = flatten_action(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[0,0,1,1,0]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub sizes: Vec<usize>,
    pub starts: Option<Vec<i64>>,
    pub action: Vec<i64>,
}

/// Supports one-dimensional positive category counts, optional signed starts and one action per component. Output is limited to 65536 entries.
pub fn flatten_action(input: &Input) -> Result<Vec<u8>, &'static str> {
    if input.sizes.len() != input.action.len()
        || input
            .starts
            .as_ref()
            .is_some_and(|v| v.len() != input.sizes.len())
    {
        return Err("shape mismatch");
    }
    let mut output = Vec::new();
    for (i, &size) in input.sizes.iter().enumerate() {
        if size == 0 || size > 65536 - output.len() {
            return Err("invalid output size");
        }
        let start = input.starts.as_ref().map_or(0, |s| s[i]);
        let index = i128::from(input.action[i]) - i128::from(start);
        if !(0..size as i128).contains(&index) {
            return Err("action outside space");
        }
        let offset = output.len();
        output.resize(offset + size, 0);
        output[offset + index as usize] = 1;
    }
    Ok(output)
}
