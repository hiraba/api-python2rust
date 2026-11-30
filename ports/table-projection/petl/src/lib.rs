//! Project and reorder named table columns.
//!
//! ```rust
//! use petl_cut::{cut, Input};
//! let input: Input = serde_json::from_str(r#"{"header":["name","qty"],"rows":[["tea",2],["rice"]],"fields":["qty","name"]}"#)?;
//! let result = cut(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[["qty","name"],[2,"tea"],[null,"rice"]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub header: Vec<String>,
    pub rows: Vec<Vec<serde_json::Value>>,
    pub fields: Vec<String>,
}

/// Uses string headers and one or more named fields. Short rows supply JSON null for missing cells; repeated selections consume successive matching header positions. Output is limited to one million selected cells.
pub fn cut(input: &Input) -> Result<Vec<Vec<serde_json::Value>>, &'static str> {
    use serde_json::Value;
    if input.fields.is_empty()
        || input.fields.len().saturating_mul(input.rows.len() + 1) > 1_000_000
    {
        return Err("Invalid selection size");
    }
    let mut positions = std::collections::HashMap::<_, std::collections::VecDeque<_>>::new();
    for (idx, name) in input.header.iter().enumerate() {
        positions.entry(name).or_default().push_back(idx);
    }
    let columns = input
        .fields
        .iter()
        .map(|name| {
            positions
                .get_mut(name)
                .and_then(|indices| indices.pop_front())
                .ok_or("No remaining column with this name")
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut table = vec![input.fields.iter().cloned().map(Value::String).collect()];
    for row in &input.rows {
        table.push(
            columns
                .iter()
                .map(|&i| row.get(i).cloned().unwrap_or(Value::Null))
                .collect(),
        );
    }
    Ok(table)
}
