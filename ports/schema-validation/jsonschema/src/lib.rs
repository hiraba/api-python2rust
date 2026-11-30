//! A local JSON Schema vocabulary for type, required, properties, items and size constraints.
//!
//! ```rust
//! use jsonschema_core::{is_valid, Input};
//! let input: Input = serde_json::from_str(r###"{"schema":{"type":"object","required":["id"],"properties":{"id":{"type":"integer"}}},"instance":{"id":7}}"###)?;
//! let result = is_valid(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Null,
    Boolean,
    Integer,
    Number,
    String,
    Array,
    Object,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Schema {
    #[serde(rename = "type")]
    pub kind: Option<Kind>,
    #[serde(default)]
    pub required: Vec<String>,
    #[serde(default)]
    pub properties: BTreeMap<String, Schema>,
    pub additional_properties: Option<bool>,
    pub items: Option<Box<Schema>>,
    pub min_items: Option<usize>,
    pub max_items: Option<usize>,
    pub min_length: Option<usize>,
    pub max_length: Option<usize>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub schema: Schema,
    pub instance: Value,
}
fn within(len: usize, lo: Option<usize>, hi: Option<usize>) -> bool {
    lo.is_none_or(|n| len >= n) && hi.is_none_or(|n| len <= n)
}
fn check(s: &Schema, v: &Value, budget: &mut usize) -> Result<bool, &'static str> {
    *budget = budget
        .checked_sub(1 + s.required.len())
        .ok_or("Validation budget exceeded")?;
    if let Some(kind) = &s.kind {
        let ok = match kind {
            Kind::Null => v.is_null(),
            Kind::Boolean => v.is_boolean(),
            Kind::Integer => {
                v.is_i64() || v.is_u64() || v.as_f64().is_some_and(|n| n.fract() == 0.0)
            }
            Kind::Number => v.is_number(),
            Kind::String => v.is_string(),
            Kind::Array => v.is_array(),
            Kind::Object => v.is_object(),
        };
        if !ok {
            return Ok(false);
        }
    }
    match v {
        Value::String(text) => Ok(within(text.chars().count(), s.min_length, s.max_length)),
        Value::Array(values) => {
            if !within(values.len(), s.min_items, s.max_items) {
                return Ok(false);
            }
            if let Some(rule) = s.items.as_deref() {
                for val in values {
                    if !check(rule, val, budget)? {
                        return Ok(false);
                    }
                }
            }
            Ok(true)
        }
        Value::Object(map) => {
            if s.required.iter().any(|k| !map.contains_key(k)) {
                return Ok(false);
            }
            for (key, val) in map {
                if let Some(rule) = s.properties.get(key) {
                    if !check(rule, val, budget)? {
                        return Ok(false);
                    }
                } else if s.additional_properties == Some(false) {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        _ => Ok(true),
    }
}
fn well_formed(s: &Schema) -> bool {
    let mut seen = HashSet::new();
    s.required.iter().all(|k| seen.insert(k))
        && s.properties.values().all(well_formed)
        && s.items.as_deref().is_none_or(well_formed)
}
pub fn is_valid(i: &Input) -> Result<bool, &'static str> {
    if !well_formed(&i.schema) {
        return Err("Required names must be unique");
    }
    check(&i.schema, &i.instance, &mut 200_000)
}
