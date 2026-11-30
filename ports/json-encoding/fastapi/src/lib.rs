//! Project JSON objects and arrays with FastAPI's field selection and null handling.
//!
//! ```rust
//! use fastapi_encoder::{jsonable_encoder, Input};
//! let input: Input = serde_json::from_str(r###"{"object":{"name":"Ada","city":null,"_sa_state":1},"exclude_none":true}"###)?;
//! let result = jsonable_encoder(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashSet;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub object: Value,
    pub include: Option<HashSet<String>>,
    pub exclude: Option<HashSet<String>>,
    #[serde(default)]
    pub exclude_none: bool,
    pub sqlalchemy_safe: Option<bool>,
}
fn encode(v: &Value, i: &Input, select: bool) -> Value {
    match v {
        Value::Array(a) => Value::Array(a.iter().map(|v| encode(v, i, select)).collect()),
        Value::Object(m) => Value::Object(
            m.iter()
                .filter(|(k, v)| {
                    !(i.exclude_none && v.is_null()
                        || i.sqlalchemy_safe.unwrap_or(true) && k.starts_with("_sa"))
                        && (!select
                            || i.include.as_ref().is_none_or(|s| s.contains(*k))
                                && i.exclude.as_ref().is_none_or(|s| !s.contains(*k)))
                })
                .map(|(k, v)| (k.clone(), encode(v, i, false)))
                .collect(),
        ),
        other => other.clone(),
    }
}
pub fn jsonable_encoder(i: &Input) -> Result<Value, &'static str> {
    Ok(encode(&i.object, i, true))
}
