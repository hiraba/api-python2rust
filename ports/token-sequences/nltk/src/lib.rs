//! Fixed-width n-grams with NLTK-compatible padding symbols.
//!
//! ```rust
//! use nltk_ngrams::{ngrams, Input};
//! let input = Input { tokens: vec!["a".into(), "b".into()], n: 2, pad_left: false,
//!     pad_right: false, left_pad_symbol: None, right_pad_symbol: None };
//! assert_eq!(ngrams(&input)?, [vec![Some("a".into()), Some("b".into())]]);
//! # Ok::<(), &'static str>(())
//! ```
use serde::Deserialize;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub tokens: Vec<String>,
    pub n: usize,
    #[serde(default)]
    pub pad_left: bool,
    #[serde(default)]
    pub pad_right: bool,
    pub left_pad_symbol: Option<String>,
    pub right_pad_symbol: Option<String>,
}
pub fn ngrams(input: &Input) -> Result<Vec<Vec<Option<String>>>, &'static str> {
    if input.n == 0 {
        if input.tokens.len() >= 100_000 {
            return Err("Output exceeds 100,000 n-grams");
        }
        return Ok(vec![Vec::new(); input.tokens.len() + 1]);
    }
    if input.n > 128 {
        return Err("n must be between 0 and 128");
    }
    let width = input.n;
    let mut tokens = Vec::new();
    if input.pad_left {
        tokens.extend(std::iter::repeat_n(
            input.left_pad_symbol.as_deref(),
            width - 1,
        ));
    }
    tokens.extend(input.tokens.iter().map(|s| Some(s.as_str())));
    if input.pad_right {
        tokens.extend(std::iter::repeat_n(
            input.right_pad_symbol.as_deref(),
            width - 1,
        ));
    }
    let windows = tokens.windows(width);
    if windows.len().saturating_mul(width) > 100_000 {
        return Err("Output exceeds 100,000 token slots");
    }
    let mut grams = Vec::with_capacity(windows.len());
    let mut bytes = 0;
    for window in windows {
        bytes += window.iter().flatten().map(|s| s.len()).sum::<usize>();
        if bytes > 4 * 1024 * 1024 {
            return Err("Output token text exceeds 4 MiB");
        }
        grams.push(window.iter().map(|t| t.map(str::to_owned)).collect());
    }
    Ok(grams)
}
