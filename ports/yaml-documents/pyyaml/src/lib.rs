//! Read YAML documents with string-valued scalars.
//!
//! ```rust
//! use pyyaml_base_load::{load_documents, Input};
//! let input: Input = serde_json::from_str(r#"{"yaml":"enabled: true\nitems: [01, 2]\n---\nname: 東京\n"}"#)?;
//! let result = load_documents(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[{"enabled":"true","items":["01","2"]},{"name":"東京"}]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

use serde_json::{Map, Value};
use yaml_rust2::parser::{Event, Parser};
fn next(parser: &mut Parser<std::str::Chars<'_>>) -> Result<Event, &'static str> {
    parser
        .next_token()
        .map(|(event, _)| event)
        .map_err(|_| "Invalid YAML")
}
fn node(
    parser: &mut Parser<std::str::Chars<'_>>,
    event: Event,
    depth: usize,
) -> Result<Value, &'static str> {
    if depth > 64 {
        return Err("YAML nesting exceeds 64");
    }
    match event {
        Event::Scalar(value, _, 0, None) => Ok(Value::String(value)),
        Event::SequenceStart(0, None) => {
            let mut items = Vec::new();
            loop {
                let e = next(parser)?;
                if e == Event::SequenceEnd {
                    break;
                }
                items.push(node(parser, e, depth + 1)?);
            }
            Ok(Value::Array(items))
        }
        Event::MappingStart(0, None) => {
            let mut map = Map::new();
            loop {
                let e = next(parser)?;
                if e == Event::MappingEnd {
                    break;
                }
                let Event::Scalar(key, _, 0, None) = e else {
                    return Err("Expected a scalar key");
                };
                let e = next(parser)?;
                map.insert(key, node(parser, e, depth + 1)?);
            }
            Ok(Value::Object(map))
        }
        _ => Err("Unsupported YAML tag, anchor or node"),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub yaml: String,
}

/// Accepts block and flow collections, scalar mapping keys and multiple documents, up to 64 nested collections. Tags, anchors, aliases and complex keys are outside this subset.
pub fn load_documents(input: &Input) -> Result<Vec<serde_json::Value>, &'static str> {
    let mut parser = Parser::new_from_str(&input.yaml);
    let mut documents = Vec::new();
    loop {
        match next(&mut parser)? {
            Event::StreamStart => continue,
            Event::StreamEnd => break,
            Event::DocumentStart => {
                let first = next(&mut parser)?;
                documents.push(node(&mut parser, first, 0)?);
                if next(&mut parser)? != Event::DocumentEnd {
                    return Err("Expected document end");
                }
            }
            _ => return Err("Invalid YAML document"),
        }
    }
    Ok(documents)
}
