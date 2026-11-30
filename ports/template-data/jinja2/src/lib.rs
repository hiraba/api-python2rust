//! Group template values into rows, padding only a nonempty final row.
//!
//! ```rust
//! use jinja_batch::{batch, Input};
//! let input: Input = serde_json::from_str(r###"{"items":[1,2,3],"width":2,"fill_with":"–"}"###)?;
//! let result = batch(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;
use serde_json::Value;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub items: Vec<Value>,
    pub width: usize,
    pub fill_with: Option<Value>,
}
pub fn batch(input: &Input) -> Result<Vec<Vec<Value>>, &'static str> {
    if !(1..=4096).contains(&input.width) {
        return Err("Width must be between 1 and 4096");
    }
    let mut rows: Vec<_> = input
        .items
        .chunks(input.width)
        .map(|c| c.to_vec())
        .collect();
    if let (Some(last), Some(fill)) = (rows.last_mut(), &input.fill_with) {
        let extra = input.width - last.len();
        if serde_json::to_vec(fill)
            .unwrap()
            .len()
            .saturating_mul(extra)
            > 1024 * 1024
        {
            return Err("Padding exceeds 1 MiB");
        }
        last.resize(input.width, fill.clone());
    }
    Ok(rows)
}
