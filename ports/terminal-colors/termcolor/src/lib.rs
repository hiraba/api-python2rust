//! Format terminal text with RGB colors.
//!
//! ```rust
//! use termcolor_rgb::{color_text, Input};
//! let input: Input = serde_json::from_str(r##"{"text":"Rust","foreground":[10,20,200],"background":[255,255,255]}"##)?;
//! let result = color_text(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""\u001b[48;2;255;255;255m\u001b[38;2;10;20;200mRust\u001b[0m""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
    pub foreground: Option<[u8; 3]>,
    pub background: Option<[u8; 3]>,
}

/// Formats foreground and background RGB triples with force_color enabled and the terminal reset sequence.
pub fn color_text(input: &Input) -> Result<String, &'static str> {
    let mut result = String::new();
    for (code, rgb) in [(48, input.background), (38, input.foreground)] {
        if let Some([r, g, b]) = rgb {
            result.push_str(&format!("\x1b[{code};2;{r};{g};{b}m"));
        }
    }
    result.push_str(&input.text);
    result.push_str("\x1b[0m");
    Ok(result)
}
