//! Encode JSON data as DynamoDB attribute values.
//!
//! ```rust
//! use boto3_dynamodb_types::{serialize, Input};
//! let input: Input = serde_json::from_str(r#"{"value":{"id":42,"labels":["new",null],"ok":true}}"#)?;
//! let result = serialize(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"{"M":{"id":{"N":"42"},"labels":{"L":[{"S":"new"},{"NULL":true}]},"ok":{"BOOL":true}}}"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

use serde_json::{Value, json};
fn attribute(value: &Value) -> Result<Value, &'static str> {
    Ok(match value {
        Value::Null => json!({"NULL":true}),
        Value::Bool(b) => json!({"BOOL":b}),
        Value::String(s) => json!({"S":s}),
        Value::Number(n) if n.is_i64() || n.is_u64() => json!({"N":n.to_string()}),
        Value::Number(_) => return Err("Expected an integer"),
        Value::Array(a) => json!({"L":a.iter().map(attribute).collect::<Result<Vec<_>,_>>()?}),
        Value::Object(m) => {
            let values = m
                .iter()
                .map(|(k, v)| Ok((k.clone(), attribute(v)?)))
                .collect::<Result<serde_json::Map<_, _>, &'static str>>()?;
            json!({"M":values})
        }
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub value: serde_json::Value,
}

/// Supports null, bool, strings, integer JSON numbers, lists and maps. Number strings retain exact 64-bit integer values.
pub fn serialize(input: &Input) -> Result<serde_json::Value, &'static str> {
    attribute(&input.value)
}
