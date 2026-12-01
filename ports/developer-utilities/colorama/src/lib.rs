//! Style terminal text with ANSI colors.
//!
//! ```rust
//! use colorama_ansi_style::{ansi_style, Input};
//! let input: Input = serde_json::from_str(r##"{"text":"OK","foreground":"green","background":"black","bright":true}"##)?;
//! let result = ansi_style(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""\u001b[1m\u001b[32m\u001b[40mOK\u001b[0m""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
    pub foreground: String,
    pub background: String,
    pub bright: bool,
}

/// Accepts the eight basic foreground and background names, optionally applies BRIGHT, and appends RESET_ALL.
pub fn ansi_style(input: &Input) -> Result<String, &'static str> {
    let colors = [
        "black", "red", "green", "yellow", "blue", "magenta", "cyan", "white",
    ];
    let index = |s: &str| colors.iter().position(|&c| c == s).ok_or("unknown color");
    Ok(format!(
        "{}\x1b[{}m\x1b[{}m{}\x1b[0m",
        if input.bright { "\x1b[1m" } else { "" },
        30 + index(&input.foreground)?,
        40 + index(&input.background)?,
        input.text
    ))
}
