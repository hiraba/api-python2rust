//! Transpose rectangular datasets including header labels.
//!
//! ```rust
//! use tablib_transpose::{transpose, Input};
//! let input: Input = serde_json::from_str(r#"{"headers":["name","qty"],"rows":[["tea",3],["rice",2]]}"#)?;
//! let result = transpose(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"{"headers":["name","tea","rice"],"rows":[["qty",3,2]]}"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(serde::Serialize)]
pub struct Table {
    pub headers: Option<Vec<serde_json::Value>>,
    pub rows: Vec<Vec<serde_json::Value>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub rows: Vec<Vec<serde_json::Value>>,
    pub headers: Option<Vec<String>>,
}

/// Accepts rectangular nonempty-width rows and optional unique string headers. An empty dataset yields null. With headers, the first original column supplies the new header values.
pub fn transpose(input: &Input) -> Result<Option<Table>, &'static str> {
    use serde_json::Value;
    let Some(first) = input.rows.first() else {
        return Ok(None);
    };
    let width = first.len();
    if width == 0 || input.rows.iter().any(|r| r.len() != width) {
        return Err("Expected a rectangular table");
    }
    let mut rows = Vec::new();
    let mut headers = None;
    if let Some(names) = &input.headers {
        let unique: std::collections::HashSet<_> = names.iter().collect();
        if unique.len() != width || names.len() != width {
            return Err("Expected one distinct header per column");
        }
        for (i, name) in names.iter().enumerate() {
            let col = std::iter::once(Value::String(name.clone()))
                .chain(input.rows.iter().map(|row| row[i].clone()))
                .collect();
            if i == 0 {
                headers = Some(col);
            } else {
                rows.push(col);
            }
        }
    } else {
        for i in 0..width {
            rows.push(input.rows.iter().map(|r| r[i].clone()).collect());
        }
    }
    Ok(Some(Table { headers, rows }))
}
