//! Recursively merge configuration dictionaries.
//!
//! ```rust
//! use ansible_merge::{merge, Input};
//! let input: Input = serde_json::from_str(r#"{"base":{"app":{"flags":["old","shared"],"workers":2}},"overlay":{"app":{"flags":["shared","new"]}},"policy":"append_rp"}"#)?;
//! let result = merge(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"{"app":{"flags":["old","shared","new"],"workers":2}}"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

use serde_json::{Map, Value};
#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum Policy {
    Replace,
    Keep,
    Append,
    Prepend,
    AppendRp,
    PrependRp,
}
// Python mapping equality treats booleans and integral floats as integers.
fn integer(value: &Value) -> Option<i128> {
    if let Value::Bool(b) = value {
        return Some(i128::from(*b));
    }
    if let Some(n) = value.as_i64() {
        return Some(i128::from(n));
    }
    if let Some(n) = value.as_u64() {
        return Some(i128::from(n));
    }
    let n = value.as_f64()?;
    (n.fract() == 0.0 && (-9223372036854775808.0..18446744073709551616.0).contains(&n))
        .then_some(n as i128)
}

fn equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => equal_maps(x, y),
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(a, b)| equal(a, b))
        }
        _ => a == b || integer(a).zip(integer(b)).is_some_and(|(x, y)| x == y),
    }
}

fn equal_maps(a: &Map<String, Value>, b: &Map<String, Value>) -> bool {
    a.len() == b.len()
        && a.iter()
            .all(|(key, value)| b.get(key).is_some_and(|other| equal(value, other)))
}

fn merge_fields(
    left: &mut Map<String, Value>,
    right: &Map<String, Value>,
    policy: Policy,
) -> Result<(), &'static str> {
    if equal_maps(left, right) {
        left.clone_from(right);
        return Ok(());
    }
    for (key, new) in right {
        match (left.get_mut(key), new) {
            (Some(Value::Object(a)), Value::Object(b)) => merge_fields(a, b, policy)?,
            (Some(Value::Array(a)), Value::Array(b)) => {
                if !a.iter().chain(b).all(Value::is_string) {
                    return Err("List mergers require strings");
                }
                if matches!(policy, Policy::AppendRp | Policy::PrependRp) {
                    let replace: std::collections::HashSet<_> =
                        b.iter().filter_map(Value::as_str).collect();
                    a.retain(|v| !replace.contains(v.as_str().unwrap()));
                }
                match policy {
                    Policy::Keep => {}
                    Policy::Replace => a.clone_from(b),
                    Policy::Append | Policy::AppendRp => a.extend_from_slice(b),
                    Policy::Prepend | Policy::PrependRp => {
                        let mut list = b.clone();
                        list.append(a);
                        *a = list;
                    }
                }
            }
            _ => {
                left.insert(key.clone(), new.clone());
            }
        }
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub base: serde_json::Map<String, serde_json::Value>,
    pub overlay: serde_json::Map<String, serde_json::Value>,
    pub policy: Policy,
}

/// Supports recursive object merging and all six list_merge policies for lists of strings. Conflicting scalar values take the right-hand value.
pub fn merge(input: &Input) -> Result<serde_json::Map<String, serde_json::Value>, &'static str> {
    let mut merged = input.base.clone();
    merge_fields(&mut merged, &input.overlay, input.policy)?;
    Ok(merged)
}
