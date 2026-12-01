//! Pad and truncate variable-length integer sequences.
//!
//! ```rust
//! use keras_pad_sequences::{pad_sequences, Input};
//! let input: Input = serde_json::from_str(r##"{"sequences":[[1,2,3],[9],[]],"maxlen":2,"padding":"pre","truncating":"post","value":0}"##)?;
//! let result = pad_sequences(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[[1,2],[0,9],[0,0]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub sequences: Vec<Vec<i64>>,
    pub maxlen: usize,
    pub padding: String,
    pub truncating: String,
    pub value: i64,
}

/// Uses signed integer sequences, an explicit positive maximum length and independent pre/post padding and truncation. Limits output to one million entries.
pub fn pad_sequences(input: &Input) -> Result<Vec<Vec<i64>>, &'static str> {
    if input.maxlen == 0 || input.sequences.len().saturating_mul(input.maxlen) > 1_000_000 {
        return Err("invalid output size");
    }
    if !matches!(input.padding.as_str(), "pre" | "post")
        || !matches!(input.truncating.as_str(), "pre" | "post")
    {
        return Err("direction must be pre or post");
    }
    let mut result = Vec::new();
    for row in &input.sequences {
        let n = row.len().min(input.maxlen);
        let start = if input.truncating == "pre" {
            row.len() - n
        } else {
            0
        };
        let offset = if input.padding == "pre" {
            input.maxlen - n
        } else {
            0
        };
        let mut padded = vec![input.value; input.maxlen];
        padded[offset..offset + n].copy_from_slice(&row[start..start + n]);
        result.push(padded);
    }
    Ok(result)
}
