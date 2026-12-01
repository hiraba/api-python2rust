//! Validate records against integer field rules.
//!
//! ```rust
//! use cerberus_integer_schema::{validate_record, Input};
//! let input: Input = serde_json::from_str(r##"{"rules":{"age":{"required":true,"min":0,"max":120}},"record":{"age":30},"allow_unknown":false}"##)?;
//! let result = validate_record(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"true"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    #[serde(default)]
    pub required: bool,
    pub min: Option<i64>,
    pub max: Option<i64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub rules: std::collections::BTreeMap<String, Rule>,
    pub record: std::collections::BTreeMap<String, serde_json::Value>,
    pub allow_unknown: bool,
}

/// Validates JSON objects against required, min and max rules with configurable unknown-field handling. Supports signed 64-bit integers and Python boolean-as-integer semantics.
pub fn validate_record(input: &Input) -> Result<bool, &'static str> {
    if !input.allow_unknown
        && input
            .record
            .keys()
            .any(|key| !input.rules.contains_key(key))
    {
        return Ok(false);
    }
    for (key, rule) in &input.rules {
        let Some(value) = input.record.get(key) else {
            if rule.required {
                return Ok(false);
            }
            continue;
        };
        let Some(n) = value.as_i64().or_else(|| value.as_bool().map(i64::from)) else {
            return Ok(false);
        };
        if rule.min.is_some_and(|m| n < m) || rule.max.is_some_and(|m| n > m) {
            return Ok(false);
        }
    }
    Ok(true)
}
