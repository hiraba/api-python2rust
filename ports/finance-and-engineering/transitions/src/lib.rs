//! Run a named finite-state machine.
//!
//! ```rust
//! use transitions_state_trace::{state_trace, Input};
//! let input: Input = serde_json::from_str(r##"{"states":["idle","running"],"initial":"idle","rules":[["start","idle","running"],["stop","running","idle"]],"events":["start","stop"]}"##)?;
//! let result = state_trace(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["idle","running","idle"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub states: Vec<String>,
    pub initial: String,
    pub rules: Vec<[String; 3]>,
    pub events: Vec<String>,
}

/// Replays deterministic (trigger, source, destination) transitions and includes the initial state in its trace.
pub fn state_trace(input: &Input) -> Result<Vec<String>, &'static str> {
    use std::collections::{HashMap, HashSet};
    let states: HashSet<_> = input.states.iter().collect();
    if states.len() != input.states.len() || !states.contains(&input.initial) {
        return Err("invalid states or initial state");
    }
    let mut rules = HashMap::new();
    for [event, from, to] in &input.rules {
        if !states.contains(from)
            || !states.contains(to)
            || rules.insert((from, event), to).is_some()
        {
            return Err("invalid or ambiguous rule");
        }
    }
    let mut state = &input.initial;
    let mut trace = vec![state.clone()];
    for event in &input.events {
        state = rules
            .get(&(state, event))
            .ok_or("invalid event in current state")?;
        trace.push(state.clone());
    }
    Ok(trace)
}
