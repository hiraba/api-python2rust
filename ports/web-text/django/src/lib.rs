//! Unicode and ASCII variants of Django's slugify.
//!
//! ```rust
//! use django_slug::{slugify, Input};
//! let input: Input = serde_json::from_str(r###"{"text":"Crème brûlée 東京","allow_unicode":true}"###)?;
//! let result = slugify(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use regex::Regex;
use serde::Deserialize;
use std::sync::LazyLock;
use unicode_normalization::UnicodeNormalization;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
    #[serde(default)]
    pub allow_unicode: bool,
}
pub fn slugify(input: &Input) -> Result<String, &'static str> {
    static INVALID: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"[^\p{L}\p{N}_\s\x1c-\x1f-]").unwrap());
    static SPACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[-\s\x1c-\x1f]+").unwrap());
    let normalized: String = if input.allow_unicode {
        input.text.nfkc().collect()
    } else {
        input.text.nfkd().filter(char::is_ascii).collect()
    };
    let lower = normalized.to_lowercase();
    let filtered = INVALID.replace_all(&lower, "");
    Ok(SPACE
        .replace_all(&filtered, "-")
        .trim_matches(['-', '_'])
        .into())
}
