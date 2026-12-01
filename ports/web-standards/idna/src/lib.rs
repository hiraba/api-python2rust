//! Encode internationalized DNS names.
//!
//! ```rust
//! use idna_ascii_domain::{ascii_domain, Input};
//! let input: Input = serde_json::from_str(r##"{"domain":"例え.テスト"}"##)?;
//! let result = ascii_domain(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""xn--r8jz45g.xn--zckzah""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub domain: String,
}

/// Applies nontransitional UTS #46 processing with STD3 rules and DNS length limits.
pub fn ascii_domain(input: &Input) -> Result<String, &'static str> {
    idna::domain_to_ascii_strict(&input.domain).map_err(|_| "invalid DNS name")
}
