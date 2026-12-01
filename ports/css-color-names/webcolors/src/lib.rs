//! Look up named CSS3 colors.
//!
//! ```rust
//! use webcolors_css3::{named_rgb, Input};
//! let input: Input = serde_json::from_str(r##"{"name":"SteelBlue"}"##)?;
//! let result = named_rgb(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[70,130,180]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

mod colors;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub name: String,
}

/// Looks up all CSS3 color names case-insensitively and returns red, green and blue channels.
pub fn named_rgb(input: &Input) -> Result<[u8; 3], &'static str> {
    let name = input.name.to_ascii_lowercase();
    let index = colors::CSS3
        .binary_search_by_key(&name.as_str(), |&(key, _)| key)
        .map_err(|_| "unknown CSS3 color name")?;
    Ok(colors::CSS3[index].1)
}
