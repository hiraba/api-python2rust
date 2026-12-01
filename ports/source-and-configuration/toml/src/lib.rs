//! Serialize an ordered TOML table.
//!
//! ```rust
//! use toml_scalar_table::{scalar_table, Input};
//! let input: Input = serde_json::from_str(r##"{"items":[["name","tea"],["sizes",[1,3]],["iced",true]]}"##)?;
//! let result = scalar_table(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""name = \"tea\"\nsizes = [ 1, 3,]\niced = true\n""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub items: Vec<(String, serde_json::Value)>,
}

/// Accepts bare keys and integers, booleans, simple single-line strings or arrays of integers. Array spacing follows the Python encoder.
pub fn scalar_table(input: &Input) -> Result<String, &'static str> {
    let mut out = String::new();
    let mut seen = std::collections::BTreeSet::new();
    for (k, v) in &input.items {
        if k.is_empty()
            || !k
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
            || !seen.insert(k)
        {
            return Err("invalid or duplicate key");
        }
        let val = match v {
            serde_json::Value::String(s)
                if !s.chars().any(|c| c.is_control() || matches!(c, '"' | '\\')) =>
            {
                format!("\"{s}\"")
            }
            serde_json::Value::Bool(b) => b.to_string(),
            serde_json::Value::Number(n) if n.is_i64() || n.is_u64() => n.to_string(),
            serde_json::Value::Array(xs) => {
                let mut buf = String::from("[");
                for x in xs {
                    if !x.is_i64() && !x.is_u64() {
                        return Err("expected integer array");
                    }
                    buf.push_str(&format!(" {x},"));
                }
                buf.push(']');
                buf
            }
            _ => return Err("unsupported value"),
        };
        out.push_str(&format!("{k} = {val}\n"));
    }
    Ok(out)
}
