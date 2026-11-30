//! Test versions against Poetry caret requirements.
//!
//! ```rust
//! use poetry_caret::{allows, Input};
//! let input: Input = serde_json::from_str(r#"{"requirement":"^0.2.3","version":"0.2.9"}"#)?;
//! let result = allows(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"true"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn release(text: &str) -> Result<([u32; 3], usize), &'static str> {
    let mut values = [0; 3];
    let mut count = 0;
    for part in text.split('.') {
        if count == 3 || part.is_empty() || !part.bytes().all(|c| c.is_ascii_digit()) {
            return Err("Expected numeric release");
        }
        values[count] = part.parse().map_err(|_| "Version component too large")?;
        count += 1;
    }
    Ok((values, count))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub requirement: String,
    pub version: String,
}

/// Accepts ^MAJOR, ^MAJOR.MINOR or ^MAJOR.MINOR.PATCH and one-to-three-component candidate versions of nonnegative u32 integers. Covers zero-major compatibility rules.
pub fn allows(input: &Input) -> Result<bool, &'static str> {
    let (lower, parts) = release(
        input
            .requirement
            .strip_prefix('^')
            .ok_or("Expected caret requirement")?,
    )?;
    let (candidate, _) = release(&input.version)?;
    let pivot = lower[..parts]
        .iter()
        .position(|v| *v != 0)
        .unwrap_or(parts - 1);
    Ok(candidate >= lower && candidate[..=pivot] == lower[..=pivot])
}
