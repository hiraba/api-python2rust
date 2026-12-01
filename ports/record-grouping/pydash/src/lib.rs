//! Group records by a string field.
//!
//! ```rust
//! use pydash_group::{group_records, Input};
//! let input: Input = serde_json::from_str(r##"{"records":[{"team":"A","id":1},{"team":"B","id":2},{"team":"A","id":3}],"field":"team"}"##)?;
//! let result = group_records(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"{"A":[{"team":"A","id":1},{"team":"A","id":3}],"B":[{"team":"B","id":2}]}"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub records: Vec<serde_json::Value>,
    pub field: String,
}

/// Groups flat or nested JSON records by a single top-level string field and preserves input order within each group.
pub fn group_records(
    input: &Input,
) -> Result<std::collections::BTreeMap<String, Vec<serde_json::Value>>, &'static str> {
    if input.field.is_empty()
        || !input
            .field
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return Err("expected a simple field name");
    }
    let mut groups = std::collections::BTreeMap::new();
    for row in &input.records {
        let key = row
            .get(&input.field)
            .and_then(|v| v.as_str())
            .ok_or("missing string grouping field")?;
        groups
            .entry(key.to_owned())
            .or_insert_with(Vec::new)
            .push(row.clone());
    }
    Ok(groups)
}
