//! Integer-label confusion matrices. Rows are true classes, columns are predictions.
//!
//! ```rust
//! use sklearn_confusion::{confusion_matrix, Input, Matrix};
//! let input = Input { y_true: vec![0, 1], y_pred: vec![0, 0], labels: None, normalize: None };
//! let Matrix::Counts(rows) = confusion_matrix(&input)? else { unreachable!() };
//! assert_eq!(rows, [vec![1, 0], vec![1, 0]]);
//! # Ok::<(), &'static str>(())
//! ```
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};

#[derive(Deserialize, Clone, Copy)]
pub enum Normalize {
    #[serde(rename = "true")]
    True,
    #[serde(rename = "pred")]
    Pred,
    #[serde(rename = "all")]
    All,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub y_true: Vec<i64>,
    pub y_pred: Vec<i64>,
    pub labels: Option<Vec<i64>>,
    pub normalize: Option<Normalize>,
}
#[derive(Serialize)]
#[serde(untagged)]
pub enum Matrix {
    Counts(Vec<Vec<u64>>),
    Fractions(Vec<Vec<f64>>),
}

pub fn confusion_matrix(input: &Input) -> Result<Matrix, &'static str> {
    if input.y_true.len() != input.y_pred.len() {
        return Err("Target arrays must have equal lengths");
    }
    if input.y_true.is_empty() {
        return Err("At least one sample is required");
    }
    let classes = match &input.labels {
        Some(labels) => {
            if labels.is_empty() {
                return Err("Explicit labels must not be empty");
            }
            labels.clone()
        }
        None => input
            .y_true
            .iter()
            .chain(&input.y_pred)
            .copied()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect(),
    };
    if classes.len() > 512 {
        return Err("At most 512 classes are supported");
    }
    let index: HashMap<_, _> = classes
        .iter()
        .copied()
        .enumerate()
        .map(|(i, cls)| (cls, i))
        .collect();
    if index.len() != classes.len() {
        return Err("Explicit labels must be distinct");
    }
    if !input.y_true.iter().any(|v| index.contains_key(v)) {
        return Err("At least one label must occur in y_true");
    }
    let n = classes.len();
    let mut counts = vec![vec![0; n]; n];
    let mut rows = vec![0; n];
    let mut columns = vec![0; n];
    let mut total = 0;
    for (a, b) in input.y_true.iter().zip(&input.y_pred) {
        if let (Some(&r), Some(&c)) = (index.get(a), index.get(b)) {
            counts[r][c] += 1;
            rows[r] += 1;
            columns[c] += 1;
            total += 1;
        }
    }
    let Some(mode) = input.normalize else {
        return Ok(Matrix::Counts(counts));
    };
    let fractions = counts
        .iter()
        .enumerate()
        .map(|(r, row)| {
            row.iter()
                .enumerate()
                .map(|(c, &v)| {
                    let d = match mode {
                        Normalize::True => rows[r],
                        Normalize::Pred => columns[c],
                        Normalize::All => total,
                    };
                    if d == 0 { 0.0 } else { v as f64 / d as f64 }
                })
                .collect()
        })
        .collect();
    Ok(Matrix::Fractions(fractions))
}
