//! String factorization with pandas' missing-value and ordering options.
//!
//! ```rust
//! use pandas_factorize::{factorize, Input};
//! let encoded = factorize(&Input {
//!     values: vec![Some("b".into()), None, Some("a".into())],
//!     sort: true,
//!     use_na_sentinel: true,
//! });
//! assert_eq!(encoded.codes, [1, -1, 0]);
//! ```
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub values: Vec<Option<String>>,
    #[serde(default)]
    pub sort: bool,
    #[serde(default = "with_sentinel")]
    pub use_na_sentinel: bool,
}
fn with_sentinel() -> bool {
    true
}
#[derive(Serialize)]
pub struct Encoding {
    pub codes: Vec<i64>,
    pub uniques: Vec<Option<String>>,
}
pub fn factorize(input: &Input) -> Encoding {
    let mut indices = HashMap::new();
    let mut uniques = Vec::new();
    for value in &input.values {
        let value = value.as_deref();
        if value.is_none() && input.use_na_sentinel {
            continue;
        }
        indices.entry(value).or_insert_with(|| {
            uniques.push(value);
            (uniques.len() - 1) as i64
        });
    }
    if input.sort {
        uniques.sort_unstable_by_key(|v| (v.is_none(), *v));
        for (i, v) in uniques.iter().enumerate() {
            indices.insert(*v, i as i64);
        }
    }
    let codes = input
        .values
        .iter()
        .map(|v| indices.get(&v.as_deref()).copied().unwrap_or(-1))
        .collect();
    Encoding {
        codes,
        uniques: uniques.into_iter().map(|v| v.map(str::to_owned)).collect(),
    }
}
