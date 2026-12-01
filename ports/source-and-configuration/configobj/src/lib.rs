//! Resolve configuration templates.
//!
//! ```rust
//! use configobj_template_values::{template_values, Input};
//! let input: Input = serde_json::from_str(r##"{"values":{"base":"/srv","dir":"${base}/tea","message":"$dir $$"},"key":"message"}"##)?;
//! let result = template_values(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""/srv/tea $""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn resolve<'a>(
    key: &'a str,
    values: &'a std::collections::BTreeMap<String, String>,
    stack: &mut Vec<&'a str>,
    budget: &mut usize,
) -> Result<String, &'static str> {
    *budget = budget.checked_sub(1).ok_or("too many substitutions")?;
    if stack.contains(&key) || stack.len() >= 32 {
        return Err("cyclic or too deep");
    }
    let mut s = values.get(key).ok_or("unknown key")?.as_str();
    stack.push(key);
    let mut out = String::new();
    while let Some((prefix, tail)) = s.split_once('$') {
        out.push_str(prefix);
        if let Some(rest) = tail.strip_prefix('$') {
            out.push('$');
            s = rest;
        } else {
            let (key, rest) = if let Some(t) = tail.strip_prefix('{') {
                t.split_once('}').ok_or("unclosed variable")?
            } else {
                let n = tail
                    .bytes()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == b'_')
                    .count();
                tail.split_at(n)
            };
            if key.is_empty() {
                return Err("empty variable");
            }
            out.push_str(&resolve(key, values, stack, budget)?);
            s = rest;
        }
        if out.len() > 1048576 {
            return Err("expanded value too long");
        }
    }
    out.push_str(s);
    stack.pop();
    if out.len() > 1048576 {
        return Err("expanded value too long");
    }
    Ok(out)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub values: std::collections::BTreeMap<String, String>,
    pub key: String,
}

/// Resolves $name, ${name} and $$ inside one section of string values, detecting cycles and missing keys.
pub fn template_values(input: &Input) -> Result<String, &'static str> {
    resolve(&input.key, &input.values, &mut Vec::new(), &mut 65536)
}
