//! Replay bounded deque operations.
//!
//! ```rust
//! use diskcache_deque::{deque, Input};
//! let input: Input = serde_json::from_str(r##"{"capacity":2,"operations":[["append","a"],["append","b"],["appendleft","z"]]}"##)?;
//! let result = deque(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["z","a"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub capacity: usize,
    pub operations: Vec<(String, String)>,
}

/// Applies append and appendleft to string items with a fixed positive capacity, then returns the queue from left to right.
pub fn deque(input: &Input) -> Result<Vec<String>, &'static str> {
    let mut q = std::collections::VecDeque::new();
    if input.capacity == 0 {
        return Err("capacity must be positive");
    }
    for (op, v) in &input.operations {
        match op.as_str() {
            "append" => {
                if q.len() == input.capacity {
                    q.pop_front();
                }
                q.push_back(v.clone());
            }
            "appendleft" => {
                if q.len() == input.capacity {
                    q.pop_back();
                }
                q.push_front(v.clone());
            }
            _ => return Err("unknown operation"),
        }
    }
    Ok(q.into_iter().collect())
}
