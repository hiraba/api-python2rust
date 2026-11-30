//! Render TSV tables from string rows.
//!
//! ```rust
//! use tabulate_tsv::{render, Input};
//! let input: Input = serde_json::from_str(r#"{"rows":[["name","qty"],["tea","02"]]}"#)?;
//! let result = render(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#""name\tqty\ntea\t02""#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub rows: Vec<Vec<String>>,
}

/// Uses tsv with number parsing and alignment disabled. Rows must be rectangular. Cells accept printable ASCII and spaces.
pub fn render(input: &Input) -> Result<String, &'static str> {
    let columns = input.rows.first().map_or(0, Vec::len);
    if columns == 0 && input.rows.iter().all(Vec::is_empty) {
        return Ok(String::new());
    }
    let mut lines = Vec::with_capacity(input.rows.len());
    for row in &input.rows {
        if row.len() != columns
            || row
                .iter()
                .any(|cell| !cell.bytes().all(|b| (32..=126).contains(&b)))
        {
            return Err("Expected rectangular rows of printable ASCII cells");
        }
        lines.push(row.join("\t").trim_end().to_owned());
    }
    Ok(lines.join("\n"))
}
