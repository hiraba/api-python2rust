//! Replay LRUCache operations using an operation counter to order evictions.
//!
//! ```rust
//! use cachetools_lru::{simulate, Input};
//! let input: Input = serde_json::from_str(r###"{"maxsize":2,"operations":[{"op":"put","key":"a","value":1},{"op":"get","key":"a"}]}"###)?;
//! let result = simulate(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase", deny_unknown_fields)]
pub enum Operation {
    Put { key: String, value: Value },
    Get { key: String },
    Delete { key: String },
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub maxsize: usize,
    pub operations: Vec<Operation>,
}
#[derive(Serialize)]
pub struct Snapshot {
    pub reads: Vec<Value>,
    pub entries: BTreeMap<String, Value>,
}
pub fn simulate(i: &Input) -> Result<Snapshot, &'static str> {
    if i.maxsize == 0 {
        return Err("maxsize must be positive");
    }
    let mut entries = HashMap::<&str, (&Value, usize)>::new();
    let mut order = BTreeMap::<usize, &str>::new();
    let mut reads = Vec::new();
    let mut budget = 4 * 1024 * 1024usize;
    for (now, op) in i.operations.iter().enumerate() {
        match op {
            Operation::Put { key, value } => {
                if let Some((_, old)) = entries.remove(key.as_str()) {
                    order.remove(&old);
                } else if entries.len() == i.maxsize {
                    let (_, oldest) = order.pop_first().unwrap();
                    entries.remove(oldest);
                }
                entries.insert(key, (value, now));
                order.insert(now, key);
            }
            Operation::Get { key } => {
                let (value, stamp) = entries.get_mut(key.as_str()).ok_or("Missing cache key")?;
                budget = budget
                    .checked_sub(serde_json::to_vec(value).unwrap().len())
                    .ok_or("Read results exceed 4 MiB")?;
                reads.push((*value).clone());
                order.remove(stamp);
                *stamp = now;
                order.insert(now, key);
            }
            Operation::Delete { key } => {
                let (_, old) = entries.remove(key.as_str()).ok_or("Missing cache key")?;
                order.remove(&old);
            }
        }
    }
    Ok(Snapshot {
        reads,
        entries: entries
            .into_iter()
            .map(|(k, (v, _))| (k.to_owned(), v.clone()))
            .collect(),
    })
}
