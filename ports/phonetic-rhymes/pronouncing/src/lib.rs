//! Extract a rhyme suffix and stress pattern.
//!
//! ```rust
//! use pronouncing_rhyme::{rhyme, Input};
//! let input: Input = serde_json::from_str(r##"{"phones":"AH0 B AW1 T"}"##)?;
//! let result = rhyme(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["AW1 T","01"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub phones: String,
}

/// Uses a single space-separated ARPAbet pronunciation with uppercase phones and optional stress digits 0–2. Returns the rhyme suffix and stress string.
pub fn rhyme(input: &Input) -> Result<(String, String), &'static str> {
    let phones: Vec<_> = input.phones.split_ascii_whitespace().collect();
    let mut rhyme = 0;
    let mut stress = String::new();
    for (i, &p) in phones.iter().enumerate() {
        let (name, mark) = if let Some(last) = p.bytes().last().filter(|b| b"012".contains(b)) {
            (&p[..p.len() - 1], Some(last))
        } else {
            (p, None)
        };
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_uppercase()) {
            return Err("invalid ARPAbet phone");
        }
        if let Some(d) = mark {
            stress.push(char::from(d));
            if d != b'0' {
                rhyme = i;
            }
        }
    }
    let suffix = if rhyme == 0 {
        input.phones.clone()
    } else {
        phones[rhyme..].join(" ")
    };
    Ok((suffix, stress))
}
