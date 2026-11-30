//! Split notebook text into version-control-friendly lines.
//!
//! ```rust
//! use nbformat_split_lines::{split_lines, Input};
//! let input: Input = serde_json::from_str(r#"{"notebook":{"cells":[{"cell_type":"markdown","source":"One\nTwo\n"}]}}"#)?;
//! let result = split_lines(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"{"cells":[{"cell_type":"markdown","source":["One\n","Two\n"]}]}"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

use serde_json::Value;
fn split_field(field: Option<&mut Value>) {
    let Some(value) = field else {
        return;
    };
    let Some(text) = value.as_str() else {
        return;
    };
    let mut lines = Vec::new();
    let mut start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if matches!(
            c,
            '\n' | '\r' | '\x0b' | '\x0c' | '\x1c'..='\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}'
        ) {
            let mut end = i + c.len_utf8();
            if c == '\r' && chars.next_if(|(_, c)| *c == '\n').is_some() {
                end += 1;
            }
            lines.push(Value::String(text[start..end].into()));
            start = end;
        }
    }
    if start < text.len() {
        lines.push(Value::String(text[start..].into()));
    }
    *value = Value::Array(lines);
}
fn split_bundle(data: &mut Value) -> Result<(), &'static str> {
    for (key, value) in data.as_object_mut().ok_or("Expected MIME bundle")? {
        if key.starts_with("text/")
            || matches!(key.as_str(), "application/javascript" | "image/svg+xml")
        {
            split_field(Some(value));
        }
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub notebook: serde_json::Value,
}

/// Accepts v4 notebook objects with cells, code outputs and attachment MIME bundles. Splits only the text fields handled by nbformat and retains line endings.
pub fn split_lines(input: &Input) -> Result<serde_json::Value, &'static str> {
    let mut notebook = input.notebook.clone();
    let cells = notebook
        .get_mut("cells")
        .and_then(Value::as_array_mut)
        .ok_or("Expected notebook cells")?;
    for cell in cells {
        split_field(cell.get_mut("source"));
        if let Some(attachments) = cell.get_mut("attachments") {
            for data in attachments
                .as_object_mut()
                .ok_or("Expected attachment map")?
                .values_mut()
            {
                split_bundle(data)?;
            }
        }
        if cell.get("cell_type").and_then(Value::as_str) == Some("code") {
            let outputs = cell
                .get_mut("outputs")
                .and_then(Value::as_array_mut)
                .ok_or("Expected code outputs")?;
            for output in outputs {
                match output.get("output_type").and_then(Value::as_str) {
                    Some("stream") => split_field(output.get_mut("text")),
                    Some("execute_result" | "display_data") => {
                        if let Some(data) = output.get_mut("data") {
                            split_bundle(data)?;
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    Ok(notebook)
}
