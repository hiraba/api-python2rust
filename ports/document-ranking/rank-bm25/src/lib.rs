//! Score tokenized documents with BM25 Okapi.
//!
//! ```rust
//! use bm25_okapi::{bm25_scores, Input};
//! let input: Input = serde_json::from_str(r##"{"corpus":[["rust"],["python"],["linux"]],"query":["rust"]}"##)?;
//! let result = bm25_scores(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[0.5108256237659907,0.0,0.0]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs()<1e-12));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub corpus: Vec<Vec<String>>,
    pub query: Vec<String>,
}

/// Uses default k1, b and epsilon on an ordered corpus with at least one token. Repeated query terms contribute repeatedly.
pub fn bm25_scores(input: &Input) -> Result<Vec<f64>, &'static str> {
    use std::collections::BTreeMap;
    let mut df = BTreeMap::new();
    let mut docs = Vec::new();
    let mut total = 0;
    for doc in &input.corpus {
        let mut counts = BTreeMap::new();
        for word in doc {
            *counts.entry(word.as_str()).or_insert(0usize) += 1;
        }
        for term in counts.keys() {
            *df.entry(*term).or_insert(0usize) += 1;
        }
        total += doc.len();
        docs.push(counts);
    }
    if total == 0 {
        return Err("corpus needs at least one token");
    }
    let n = docs.len() as f64;
    let avg = total as f64 / n;
    let idfs: BTreeMap<_, _> = df
        .into_iter()
        .map(|(word, f)| (word, (n - f as f64 + 0.5).ln() - (f as f64 + 0.5).ln()))
        .collect();
    let floor = 0.25 * idfs.values().sum::<f64>() / idfs.len() as f64;
    let mut query = BTreeMap::new();
    for term in &input.query {
        *query.entry(term.as_str()).or_insert(0usize) += 1;
    }
    Ok(docs
        .iter()
        .zip(&input.corpus)
        .map(|(counts, doc)| {
            let norm = 1.5 * (0.25 + 0.75 * doc.len() as f64 / avg);
            counts
                .iter()
                .filter_map(|(word, &freq)| {
                    let times = *query.get(word)?;
                    let idf = idfs[word];
                    Some(
                        times as f64 * (if idf < 0.0 { floor } else { idf }) * (freq as f64 * 2.5)
                            / (freq as f64 + norm),
                    )
                })
                .sum()
        })
        .collect())
}
