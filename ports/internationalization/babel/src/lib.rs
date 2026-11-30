//! CLDR standard list formatting for English, French, German and Japanese.
//!
//! ```rust
//! use babel_lists::{format_list, Input};
//! let input: Input = serde_json::from_str(r###"{"locale":"en","items":["tea","coffee","water"]}"###)?;
//! let result = format_list(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub locale: String,
    pub items: Vec<String>,
}
pub fn format_list(i: &Input) -> Result<String, &'static str> {
    let (separator, pair, last) = match i.locale.as_str() {
        "en" => (", ", " and ", ", and "),
        "fr" => (", ", " et ", " et "),
        "de" => (", ", " und ", " und "),
        "ja" => ("、", "、", "、"),
        _ => return Err("Supported locales are en, fr, de and ja"),
    };
    Ok(match i.items.as_slice() {
        [] => String::new(),
        [one] => one.clone(),
        [a, b] => format!("{a}{pair}{b}"),
        [head @ .., tail] => format!("{}{last}{tail}", head.join(separator)),
    })
}
