//! Split XML expanded names into namespace and local name.
//!
//! ```rust
//! use lxml_qname::{qname, Input};
//! let input: Input = serde_json::from_str(r#"{"name":"{urn:catalog}item-id"}"#)?;
//! let result = qname(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["urn:catalog","item-id"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub name: String,
}

/// Accepts Clark notation and unqualified ASCII NCNames. Namespace strings may contain Unicode. Returns [namespace or null, local name].
pub fn qname(input: &Input) -> Result<(Option<String>, String), &'static str> {
    let (namespace, local) = if let Some(rest) = input.name.strip_prefix('{') {
        let (ns, local) = rest.split_once('}').ok_or("Unclosed namespace")?;
        ((!ns.is_empty()).then(|| ns.to_owned()), local)
    } else {
        (None, input.name.as_str())
    };
    let mut chars = local.bytes();
    if !chars
        .next()
        .is_some_and(|c| c == b'_' || c.is_ascii_alphabetic())
        || !chars.all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
    {
        return Err("Expected ASCII XML local name");
    }
    Ok((namespace, local.into()))
}
