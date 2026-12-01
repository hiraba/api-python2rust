//! Encode absolute DNS names without compression.
//!
//! ```rust
//! use dns_wire_name::{wire_name, Input};
//! let input: Input = serde_json::from_str(r##"{"name":"www.Example.org."}"##)?;
//! let result = wire_name(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[3,119,119,119,7,69,120,97,109,112,108,101,3,111,114,103,0]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub name: String,
}

/// Handles ASCII letter, digit, underscore and hyphen labels, including the root. Relative spellings are completed against the root.
pub fn wire_name(input: &Input) -> Result<Vec<u8>, &'static str> {
    if input.name == "." {
        return Ok(vec![0]);
    }
    let mut out = Vec::new();
    for label in input
        .name
        .strip_suffix('.')
        .unwrap_or(&input.name)
        .split('.')
    {
        if label.is_empty()
            || label.len() > 63
            || !label
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
        {
            return Err("invalid DNS label");
        }
        out.push(label.len() as u8);
        out.extend(label.as_bytes());
    }
    out.push(0);
    if out.len() > 255 {
        return Err("name exceeds 255 octets");
    }
    Ok(out)
}
