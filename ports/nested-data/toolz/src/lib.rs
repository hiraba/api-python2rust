//! Associate a value below string keys in a fresh JSON mapping.
//!
//! ```rust
//! use toolz_assoc::{assoc_in, Input};
//! let input: Input = serde_json::from_str(r###"{"mapping":{"user":{"id":3}},"keys":["user","name"],"value":"Ada"}"###)?;
//! let result = assoc_in(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;
use serde_json::{Map, Value};
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub mapping: Map<String, Value>,
    pub keys: Vec<String>,
    pub value: Value,
}
pub fn assoc_in(i: &Input) -> Result<Map<String, Value>, &'static str> {
    if i.keys.len() > 64 {
        return Err("Path exceeds 64 components");
    }
    let (last, parents) = i.keys.split_last().ok_or("Expected at least one key")?;
    let mut out = i.mapping.clone();
    let mut current = &mut out;
    for k in parents {
        current = current
            .entry(k)
            .or_insert_with(|| Value::Object(Map::new()))
            .as_object_mut()
            .ok_or("Intermediate value must be a mapping")?
    }
    current.insert(last.clone(), i.value.clone());
    Ok(out)
}
