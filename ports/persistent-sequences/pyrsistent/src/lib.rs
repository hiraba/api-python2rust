//! Apply indexed updates to a persistent vector.
//!
//! ```rust
//! use pyrsistent_vector::{set_many, Input};
//! let input: Input = serde_json::from_str(r#"{"values":[1,2],"updates":[[-1,3],[2,4]]}"#)?;
//! let result = set_many(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#"[1,3,4]"#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub values: Vec<serde_json::Value>,
    pub updates: Vec<(i64, serde_json::Value)>,
}

/// Updates run in order on a copy. Negative indices count from the end and an index equal to the current length appends a value.
pub fn set_many(input: &Input) -> Result<Vec<serde_json::Value>, &'static str> {
    let mut values = input.values.clone();
    for (index, value) in &input.updates {
        let len = values.len() as i64;
        let offset = if *index < 0 { len + index } else { *index };
        if offset == len {
            values.push(value.clone());
        } else if (0..len).contains(&offset) {
            values[offset as usize] = value.clone();
        } else {
            return Err("Vector index outside valid range");
        }
    }
    Ok(values)
}
