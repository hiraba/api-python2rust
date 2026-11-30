//! Overlapping or disjoint fixed-size windows with more-itertools' trailing padding.
//!
//! ```rust
//! use more_itertools_window::{windowed, Input};
//! let input: Input = serde_json::from_str(r###"{"items":[1,2,3,4],"n":3,"step":2}"###)?;
//! let result = windowed(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;
use serde_json::Value;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub items: Vec<Value>,
    pub n: usize,
    pub step: Option<usize>,
    #[serde(default)]
    pub fillvalue: Value,
}
pub fn windowed(i: &Input) -> Result<Vec<Vec<Value>>, &'static str> {
    let step = i.step.unwrap_or(1);
    if i.n == 0 || i.n > 4096 || step == 0 {
        return Err("Expected a positive step and width 1 to 4096");
    }
    let len = i.items.len();
    if len == 0 {
        return Ok(Vec::new());
    }
    let padding = if len < i.n {
        i.n - len
    } else {
        step.min(i.n) - 1
    };
    let last = (len + padding) - i.n;
    let mut output = Vec::new();
    let sizes: Vec<_> = i
        .items
        .iter()
        .map(|v| serde_json::to_vec(v).unwrap().len())
        .collect();
    let fill_size = serde_json::to_vec(&i.fillvalue).unwrap().len();
    let mut budget = 4 * 1024 * 1024usize;
    for start in (0..=last).step_by(step) {
        if (output.len() + 1) * i.n > 100_000 {
            return Err("Output exceeds 100,000 values");
        }
        let mut row = Vec::with_capacity(i.n);
        for pos in start..start + i.n {
            let bytes = sizes.get(pos).copied().unwrap_or(fill_size);
            budget = budget.checked_sub(bytes).ok_or("Output exceeds 4 MiB")?;
            row.push(i.items.get(pos).unwrap_or(&i.fillvalue).clone());
        }
        output.push(row)
    }
    Ok(output)
}
