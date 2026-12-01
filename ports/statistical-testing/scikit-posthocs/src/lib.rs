//! Format a matrix of pairwise p-values.
//!
//! ```rust
//! use posthocs_significance_table::{significance_table, Input};
//! let input: Input = serde_json::from_str(r##"{"matrix":[[1,0.001,0.05],[0.001,1,0.8],[0.05,0.8,1]],"lower":true,"upper":true}"##)?;
//! let result = significance_table(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[["-","**","0.05"],["**","-","NS"],["0.05","NS","-"]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub matrix: Vec<Vec<f64>>,
    pub lower: bool,
    pub upper: bool,
}

/// Accepts square matrices of probabilities and independently selects the upper or lower triangle. The exact 0.05 boundary retains its numeric label.
pub fn significance_table(input: &Input) -> Result<Vec<Vec<String>>, &'static str> {
    let n = input.matrix.len();
    if !input.upper && !input.lower {
        return Err("select at least one triangle");
    }
    input
        .matrix
        .iter()
        .enumerate()
        .map(|(i, row)| {
            if row.len() != n {
                return Err("expected square matrix");
            }
            row.iter()
                .enumerate()
                .map(|(j, p)| {
                    if !(0.0..=1.0).contains(p) {
                        return Err("invalid probability");
                    }
                    Ok(if i == j {
                        "-"
                    } else if (i > j && !input.lower) || (i < j && !input.upper) {
                        ""
                    } else if *p < 0.001 {
                        "***"
                    } else if *p < 0.01 {
                        "**"
                    } else if *p < 0.05 {
                        "*"
                    } else if *p == 0.05 {
                        "0.05"
                    } else {
                        "NS"
                    }
                    .to_owned())
                })
                .collect()
        })
        .collect()
}
