//! Calculate word error rate.
//!
//! ```rust
//! use jiwer_word_error::{word_error_rate, Input};
//! let input: Input = serde_json::from_str(r##"{"reference":"we saw three birds","hypothesis":"we saw birds"}"##)?;
//! let result = word_error_rate(&input)?;
//! assert!((result - 0.25).abs() < 1e-10);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn words(text: &str) -> Result<Vec<&str>, &'static str> {
    if text.chars().any(|c| c.is_whitespace() && c != ' ') {
        return Err("use spaces between words");
    }
    let tokens: Vec<_> = text.split(' ').filter(|s| !s.is_empty()).collect();
    if tokens.len() > 2048 {
        return Err("utterance exceeds 2048 words");
    }
    Ok(tokens)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub reference: String,
    pub hypothesis: String,
}

/// Computes case-sensitive edit distance over space-separated single utterances with up to 2048 words per side. An empty reference counts insertions.
pub fn word_error_rate(input: &Input) -> Result<f64, &'static str> {
    let reference = words(&input.reference)?;
    let hypothesis = words(&input.hypothesis)?;
    if reference.is_empty() {
        return Ok(hypothesis.len() as f64);
    }
    let mut costs: Vec<_> = (0..=hypothesis.len()).collect();
    for (row, expected) in reference.iter().enumerate() {
        let mut diagonal = costs[0];
        costs[0] = row + 1;
        for (i, actual) in hypothesis.iter().enumerate() {
            let old = costs[i + 1];
            costs[i + 1] = (diagonal + usize::from(expected != actual))
                .min(costs[i] + 1)
                .min(old + 1);
            diagonal = old;
        }
    }
    Ok(costs[hypothesis.len()] as f64 / reference.len() as f64)
}
