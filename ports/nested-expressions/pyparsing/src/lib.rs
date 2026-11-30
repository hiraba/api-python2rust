//! Parse balanced parenthesized lists of words.
//!
//! ```rust
//! use pyparsing_nested::{parse_nested, Input};
//! let input: Input = serde_json::from_str(r#"{"expression":"(root (left x-y) (right))"}"#)?;
//! let result = parse_nested(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["root",["left","x-y"],["right"]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn word(c: char) -> bool {
    c.is_ascii_alphanumeric() || "._-".contains(c)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub expression: String,
}

/// Uses nested_expr with an explicit ASCII word grammar (letters, digits, _, - and .) and no ignored expressions. Requires one balanced top-level group; maximum depth is 64.
pub fn parse_nested(input: &Input) -> Result<serde_json::Value, &'static str> {
    use serde_json::Value;
    let mut stack: Vec<Vec<Value>> = Vec::new();
    let mut result = None;
    let mut chars = input.expression.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            ' ' | '\r' | '\n' | '\t' => {}
            '(' => {
                if result.is_some() || stack.len() >= 64 {
                    return Err("Extra group or nesting limit exceeded");
                }
                stack.push(Vec::new());
            }
            ')' => {
                let group = Value::Array(stack.pop().ok_or("Unexpected closing parenthesis")?);
                if let Some(parent) = stack.last_mut() {
                    parent.push(group);
                } else {
                    result = Some(group);
                }
            }
            c if word(c) => {
                let mut token = c.to_string();
                while let Some(c) = chars.next_if(|&c| word(c)) {
                    token.push(c);
                }
                stack
                    .last_mut()
                    .ok_or("Expected parenthesized group")?
                    .push(Value::String(token));
            }
            _ => return Err("Invalid word character"),
        }
    }
    if !stack.is_empty() {
        return Err("Unclosed group");
    }
    result.ok_or("Missing group")
}
