//! Convert XML elements, attributes and text to JSON.
//!
//! ```rust
//! use xmltodict_elements::{parse_xml, Input};
//! let input: Input = serde_json::from_str(r#"{"xml":"<catalog lang=\"ja\"><item>茶</item><item>水</item></catalog>"}"#)?;
//! let result = parse_xml(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"{"catalog":{"@lang":"ja","item":["茶","水"]}}"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

use serde_json::{Map, Value};
fn element(node: roxmltree::Node<'_, '_>, depth: usize) -> Result<Value, &'static str> {
    if depth >= 64 || node.namespaces().len() > 0 {
        return Err("Expected namespace-free XML up to 64 levels");
    }
    let mut fields = Map::new();
    for attr in node.attributes() {
        if attr.namespace().is_some() {
            return Err("Unsupported namespace");
        }
        fields.insert(
            format!("@{}", attr.name()),
            Value::String(attr.value().into()),
        );
    }
    let mut text = String::new();
    for child in node.children() {
        if child.is_text() {
            text.push_str(child.text().unwrap_or(""));
        } else if child.is_element() {
            let value = element(child, depth + 1)?;
            match fields.entry(child.tag_name().name()) {
                serde_json::map::Entry::Vacant(slot) => {
                    slot.insert(value);
                }
                serde_json::map::Entry::Occupied(mut slot) => {
                    let prev = slot.get_mut();
                    if let Value::Array(items) = prev {
                        items.push(value);
                    } else {
                        *prev = Value::Array(vec![prev.take(), value]);
                    }
                }
            }
        }
    }
    let text = text.trim();
    if fields.is_empty() {
        return Ok(if text.is_empty() {
            Value::Null
        } else {
            Value::String(text.into())
        });
    }
    if !text.is_empty() {
        fields.insert("#text".into(), Value::String(text.into()));
    }
    Ok(Value::Object(fields))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub xml: String,
}

/// Namespace-free XML uses @ for attributes and #text for mixed content. Repeated siblings become arrays. Handles up to 64 levels and excludes DTDs.
pub fn parse_xml(input: &Input) -> Result<serde_json::Value, &'static str> {
    let doc = roxmltree::Document::parse(&input.xml).map_err(|_| "Invalid XML or DTD")?;
    let root = doc.root_element();
    Ok(serde_json::json!({(root.tag_name().name()):element(root,0)?}))
}
