//! Render an ASCII table with a heading row.
//!
//! ```rust
//! use terminaltables_ascii::{ascii_table, Input};
//! let input: Input = serde_json::from_str(r##"{"rows":[["name","n"],["Ada","3"]]}"##)?;
//! let result = ascii_table(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""+------+---+\n| name | n |\n+------+---+\n| Ada  | 3 |\n+------+---+""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub rows: Vec<Vec<String>>,
}

/// Renders rectangular tables of printable single-line ASCII cells, left aligned with default borders. The first row is the heading. Output is limited to four million bytes.
pub fn ascii_table(input: &Input) -> Result<String, &'static str> {
    let cols = input.rows.first().map_or(0, Vec::len);
    if cols == 0 {
        return Err("expected at least one row and column");
    }
    let mut widths = vec![0; cols];
    for row in &input.rows {
        if row.len() != cols {
            return Err("ragged table");
        }
        for (s, w) in row.iter().zip(&mut widths) {
            if !s.bytes().all(|b| (32..=126).contains(&b)) {
                return Err("expected printable ASCII cells");
            }
            *w = (*w).max(s.len());
        }
    }
    let line_len = 1 + widths.iter().sum::<usize>() + 3 * cols;
    if line_len
        .saturating_add(1)
        .saturating_mul(input.rows.len() + 3)
        > 4_000_000
    {
        return Err("table exceeds output limit");
    }
    let border = format!(
        "+{}+",
        widths
            .iter()
            .map(|w| "-".repeat(w + 2))
            .collect::<Vec<_>>()
            .join("+")
    );
    let mut lines = vec![border.clone()];
    for (i, row) in input.rows.iter().enumerate() {
        let cells = row
            .iter()
            .zip(&widths)
            .map(|(s, w)| format!(" {s:<w$} "))
            .collect::<Vec<_>>();
        lines.push(format!("|{}|", cells.join("|")));
        if i == 0 && input.rows.len() > 1 {
            lines.push(border.clone());
        }
    }
    lines.push(border);
    Ok(lines.join("\n"))
}
