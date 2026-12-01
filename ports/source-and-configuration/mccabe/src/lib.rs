//! Measure control-flow graph complexity.
//!
//! ```rust
//! use mccabe_graph_complexity::{graph_complexity, Input};
//! let input: Input = serde_json::from_str(r##"{"edges":[["entry","yes"],["entry","no"],["yes","done"],["no","done"]]}"##)?;
//! let result = graph_complexity(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"2"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub edges: Vec<[String; 2]>,
}

/// Replays PathGraph.connect in input order and returns the resulting edge count minus vertex count plus two.
pub fn graph_complexity(input: &Input) -> Result<i64, &'static str> {
    let mut outgoing = std::collections::HashMap::new();
    for [source, destination] in &input.edges {
        *outgoing.entry(source).or_insert(0_i64) += 1;
        // PathGraph.connect resets the destination's outgoing list, including for a self-loop.
        outgoing.insert(destination, 0);
    }
    Ok(outgoing.values().sum::<i64>() - outgoing.len() as i64 + 2)
}
