//! Extract plain text from OpenDocument paragraph runs.
//!
//! ```rust
//! use odfpy_paragraph_text::{paragraph_text, Input};
//! let input: Input = serde_json::from_str(r##"{"runs":[{"text":"A"},{"spaces":3},"tab",{"text":"B"},"break"]}"##)?;
//! let result = paragraph_text(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""A   \tB\n""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Run {
    Text(String),
    Tab,
    Break,
    Spaces(usize),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub runs: Vec<Run>,
}

/// Supports ordered text, tab, line-break and counted space runs. Space runs accept up to one million output bytes per paragraph.
pub fn paragraph_text(input: &Input) -> Result<String, &'static str> {
    let mut text = String::new();
    for run in &input.runs {
        let value = match run {
            Run::Text(s) => s.as_str(),
            Run::Tab => "\t",
            Run::Break => "\n",
            Run::Spaces(n) => {
                if *n > 1_000_000 - text.len() {
                    return Err("paragraph too large");
                }
                text.extend(std::iter::repeat_n(' ', *n));
                continue;
            }
        };
        if value.len() > 1_000_000 - text.len() {
            return Err("paragraph too large");
        }
        text.push_str(value);
    }
    Ok(text)
}
