//! Edit distance and padded Hamming distance on Unicode scalar values.
//!
//! ```rust
//! use textdistance_edit::{distance, Input};
//! let input: Input = serde_json::from_str(r###"{"metric":"levenshtein","a":"kitten","b":"sitting"}"###)?;
//! let result = distance(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;
#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Metric {
    Levenshtein,
    Hamming,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub metric: Metric,
    pub a: String,
    pub b: String,
}
pub fn distance(i: &Input) -> Result<usize, &'static str> {
    let mut a: Vec<_> = i.a.chars().collect();
    let mut b: Vec<_> = i.b.chars().collect();
    if b.len() > a.len() {
        std::mem::swap(&mut a, &mut b)
    }
    if matches!(i.metric, Metric::Hamming) {
        return Ok(a.len() - b.len() + a.iter().zip(&b).filter(|(x, y)| x != y).count());
    }
    if a.len().saturating_mul(b.len()) > 4_000_000 {
        return Err("Edit distance exceeds four million character pairs");
    }
    let mut row: Vec<_> = (0..=b.len()).collect();
    for (j, x) in a.iter().enumerate() {
        let mut prev = row[0];
        row[0] = j + 1;
        for (k, y) in b.iter().enumerate() {
            let upper = row[k + 1];
            row[k + 1] = (prev + usize::from(x != y)).min(upper + 1).min(row[k] + 1);
            prev = upper
        }
    }
    Ok(row[b.len()])
}
