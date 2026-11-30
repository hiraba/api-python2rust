//! Sort JSON objects by a string-valued field.
//!
//! ```rust
//! use jmespath_sort_by::{sort_by, Input};
//! let input: Input = serde_json::from_str(r#"{"items":[{"name":"pear"},{"name":"apple"}],"field":"name"}"#)?;
//! let result = sort_by(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#"[{"name":"apple"},{"name":"pear"}]"#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub items: Vec<serde_json::Value>,
    pub field: String,
}

/// Implements sort_by(@, &field) for one literal object key and string sort keys. Missing or non-string keys return an error.
pub fn sort_by(input: &Input) -> Result<Vec<serde_json::Value>, &'static str> {
    let mut pairs = Vec::with_capacity(input.items.len());
    for item in &input.items {
        let key = item
            .get(&input.field)
            .and_then(|v| v.as_str())
            .ok_or("Expected string-valued sort key")?;
        pairs.push((key, item));
    }
    pairs.sort_by(|a, b| a.0.cmp(b.0));
    Ok(pairs.into_iter().map(|(_, item)| item.clone()).collect())
}
