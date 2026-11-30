//! Plan model-weight shards from ordered tensor sizes.
//!
//! ```rust
//! use hf_weight_shards::{plan_shards, Input};
//! let input: Input = serde_json::from_str(r#"{"tensors":[["a",4],["b",9],["c",3]],"limit":8}"#)?;
//! let result = plan_shards(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[["b"],["a","c"]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub tensors: Vec<(String, u64)>,
    pub limit: u64,
}

/// Supply distinct tensor names and byte sizes without shared storage. Returns the names inside each shard in reference file order, including standalone oversized tensors.
pub fn plan_shards(input: &Input) -> Result<Vec<Vec<String>>, &'static str> {
    let mut seen = std::collections::HashSet::new();
    let mut shards = Vec::new();
    let mut pending = Vec::new();
    let mut used = 0;
    for (name, size) in &input.tensors {
        if !seen.insert(name) {
            return Err("Tensor names must be unique");
        }
        if *size > input.limit {
            shards.push(vec![name.clone()]);
            continue;
        }
        if *size > input.limit - used {
            shards.push(std::mem::take(&mut pending));
            used = 0;
        }
        used += size;
        pending.push(name.clone());
    }
    if !pending.is_empty() {
        shards.push(pending);
    }
    Ok(shards)
}
