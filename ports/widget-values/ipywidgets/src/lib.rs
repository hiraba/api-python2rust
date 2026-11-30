//! Validate and clamp integer slider intervals.
//!
//! ```rust
//! use ipywidgets_range::{bounded_range, Input};
//! let input: Input = serde_json::from_str(r#"{"min":-4,"max":12,"value":[-6,8]}"#)?;
//! let result = bounded_range(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[-4,8]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub min: i64,
    pub max: i64,
    pub value: [i64; 2],
}

/// Sets an ordered pair on a slider with fixed inclusive i64 limits. Reversed limits or endpoints are rejected.
pub fn bounded_range(input: &Input) -> Result<[i64; 2], &'static str> {
    if input.min > input.max || input.value[0] > input.value[1] {
        return Err("Limits and endpoints must be ordered");
    }
    Ok(input.value.map(|v| v.clamp(input.min, input.max)))
}
