//! Simulate a first-come-first-served resource.
//!
//! ```rust
//! use simpy_resource::{service_times, Input};
//! let input: Input = serde_json::from_str(r##"{"capacity":2,"jobs":[[0,5],[0,2],[1,4],[3,1]]}"##)?;
//! let result = service_times(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[[0,5],[0,2],[2,6],[5,6]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub capacity: usize,
    pub jobs: Vec<(u64, u64)>,
}

/// Schedules jobs given in nondecreasing arrival order on identical servers. Returns each service start and finish time. Ties follow input order. Capacity ranges from 1 to 4096.
pub fn service_times(input: &Input) -> Result<Vec<(u64, u64)>, &'static str> {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    if !(1..=4096).contains(&input.capacity) {
        return Err("capacity must be 1 through 4096");
    }
    let mut free = BinaryHeap::from(vec![Reverse(0u64); input.capacity]);
    let mut output = Vec::new();
    let mut previous = 0;
    for &(arrival, duration) in &input.jobs {
        if arrival < previous {
            return Err("jobs must be in arrival order");
        }
        previous = arrival;
        let mut next = free.peek_mut().ok_or("empty resource")?;
        let start = arrival.max(next.0);
        let finish = start.checked_add(duration).ok_or("time overflow")?;
        *next = Reverse(finish);
        output.push((start, finish));
    }
    Ok(output)
}
