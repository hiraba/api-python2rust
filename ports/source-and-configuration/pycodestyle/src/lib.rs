//! Measure leading indentation.
//!
//! ```rust
//! use pycodestyle_indent_widths::{indent_widths, Input};
//! let input: Input = serde_json::from_str(r##"{"lines":["  x"," \tx","\t  y",""]}"##)?;
//! let result = indent_widths(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[2,8,10,0]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub lines: Vec<String>,
}

/// Computes each line's indentation with tab stops every eight columns. Input lines use spaces, tabs and printable characters.
pub fn indent_widths(input: &Input) -> Result<Vec<usize>, &'static str> {
    input
        .lines
        .iter()
        .map(|line| {
            if line
                .chars()
                .any(|c| c != '\t' && (c.is_control() || c.is_whitespace() && c != ' '))
            {
                return Err("expected a single line with ASCII indentation");
            }
            let mut width = 0;
            for c in line.chars() {
                match c {
                    ' ' => width += 1,
                    '\t' => width = (width / 8 + 1) * 8,
                    _ => break,
                }
            }
            Ok(width)
        })
        .collect()
}
