//! Filter and order rows by a membership query.
//!
//! ```rust
//! use peewee_membership::{select_rows, Input};
//! let input: Input = serde_json::from_str(r##"{"rows":[["Zoe",22],["Ada",30],["Al",22]],"ages":[22]}"##)?;
//! let result = select_rows(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[["Al",22],["Zoe",22]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub rows: Vec<(String, i64)>,
    pub ages: Vec<i64>,
}

/// Models a SQLite table of (name, age) rows. Filters by integer ages, then orders by name and insertion order for ties. Duplicates are preserved.
pub fn select_rows(input: &Input) -> Result<Vec<(String, i64)>, &'static str> {
    let ages: std::collections::HashSet<_> = input.ages.iter().copied().collect();
    let mut rows: Vec<_> = input
        .rows
        .iter()
        .filter(|(_, age)| ages.contains(age))
        .cloned()
        .collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(rows)
}
