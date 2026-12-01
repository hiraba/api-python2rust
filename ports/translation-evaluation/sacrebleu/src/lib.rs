//! Score a translation with sentence BLEU.
//!
//! ```rust
//! use sacrebleu_sentence::{sentence_bleu, Input};
//! let input: Input = serde_json::from_str(r##"{"hypothesis":"the blue bird","reference":"the small blue bird"}"##)?;
//! let result = sentence_bleu(&input)?;
//! assert!((result - 45.13864405503391).abs() < 1e-10);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub hypothesis: String,
    pub reference: String,
}

/// Uses one reference, case-sensitive whitespace tokenization, effective order up to four and exponential smoothing. Accepts up to 8192 words per sentence.
pub fn sentence_bleu(input: &Input) -> Result<f64, &'static str> {
    use std::collections::HashMap;
    let separator = |c: char| c.is_whitespace() || matches!(c, '\u{1c}'..='\u{1f}');
    let hyp: Vec<_> = input
        .hypothesis
        .split(separator)
        .filter(|s| !s.is_empty())
        .collect();
    let reference: Vec<_> = input
        .reference
        .split(separator)
        .filter(|s| !s.is_empty())
        .collect();
    if hyp.len().max(reference.len()) > 8192 {
        return Err("sentence exceeds 8192 words");
    }
    if hyp.is_empty() {
        return Ok(0.0);
    }
    let order = hyp.len().min(4);
    let mut smoothing = 1.0;
    let mut logs = 0.0;
    for n in 1..=order {
        let mut counts = HashMap::new();
        for gram in reference.windows(n) {
            *counts.entry(gram).or_insert(0usize) += 1;
        }
        let mut hits = 0;
        for gram in hyp.windows(n) {
            if let Some(left) = counts.get_mut(gram)
                && *left > 0
            {
                hits += 1;
                *left -= 1;
            }
        }
        if n == 1 && hits == 0 {
            return Ok(0.0);
        }
        let total = (hyp.len() + 1 - n) as f64;
        let precision = if hits == 0 {
            smoothing *= 2.0;
            1.0 / (smoothing * total)
        } else {
            hits as f64 / total
        };
        logs += precision.ln();
    }
    let penalty = (1.0 - reference.len() as f64 / hyp.len() as f64).min(0.0);
    Ok(100.0 * (penalty + logs / order as f64).exp())
}
