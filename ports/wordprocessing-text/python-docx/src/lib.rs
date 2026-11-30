//! Convert text into WordprocessingML run content.
//!
//! ```rust
//! use docx_run_content::{run_content, Input};
//! let input: Input = serde_json::from_str(r#"{"text":"担当\tA\n完了"}"#)?;
//! let result = run_content(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[["t","担当"],["tab",""],["t","A"],["br",""],["t","完了"]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
}

/// Returns ordered [local tag, text] pairs for w:t, w:tab and w:br. Each CR or LF creates one line break. Accepts XML 1.0 text characters.
pub fn run_content(input: &Input) -> Result<Vec<(&'static str, String)>, &'static str> {
    let mut result = Vec::new();
    let mut pending = String::new();
    for c in input.text.chars() {
        let tag = match c {
            '\t' => "tab",
            '\r' | '\n' => "br",
            '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}' => {
                pending.push(c);
                continue;
            }
            _ => return Err("Invalid XML character"),
        };
        if !pending.is_empty() {
            result.push(("t", std::mem::take(&mut pending)));
        }
        result.push((tag, String::new()));
    }
    if !pending.is_empty() {
        result.push(("t", pending));
    }
    Ok(result)
}
