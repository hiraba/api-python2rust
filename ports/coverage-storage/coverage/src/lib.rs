//! Pack covered line numbers into a bitmap.
//!
//! ```rust
//! use coverage_line_bits::{pack, Input};
//! let input: Input = serde_json::from_str(r#"{"lines":[1,3,8,11]}"#)?;
//! let result = pack(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[10,9]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub lines: Vec<u32>,
}

/// Accepts nonnegative line numbers, including repeats. Limits the resulting bitmap to 1 MiB.
pub fn pack(input: &Input) -> Result<Vec<u8>, &'static str> {
    let Some(&maximum) = input.lines.iter().max() else {
        return Ok(Vec::new());
    };
    let bytes = (maximum / 8 + 1) as usize;
    if bytes > 1024 * 1024 {
        return Err("Bitmap exceeds 1 MiB");
    }
    let mut bits = vec![0; bytes];
    for &line in &input.lines {
        bits[(line / 8) as usize] |= 1u8 << (line % 8);
    }
    Ok(bits)
}
