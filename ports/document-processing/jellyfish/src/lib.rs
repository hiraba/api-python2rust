//! Encode English surnames with Soundex.
//!
//! ```rust
//! use jellyfish_soundex_code::{soundex_code, Input};
//! let input: Input = serde_json::from_str(r##"{"name":"Robert"}"##)?;
//! let result = soundex_code(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""R163""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn code(b: u8) -> u8 {
    match b {
        b'B' | b'F' | b'P' | b'V' => 1,
        b'C' | b'G' | b'J' | b'K' | b'Q' | b'S' | b'X' | b'Z' => 2,
        b'D' | b'T' => 3,
        b'L' => 4,
        b'M' | b'N' => 5,
        b'R' => 6,
        _ => 0,
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub name: String,
}

/// Accepts ASCII letters and produces the four-character American Soundex code.
pub fn soundex_code(input: &Input) -> Result<String, &'static str> {
    let s = input.name.to_ascii_uppercase();
    if !s.bytes().all(|b| b.is_ascii_uppercase()) {
        return Err("expected ASCII letters");
    }
    let mut chars = s.bytes();
    let Some(first) = chars.next() else {
        return Ok(String::new());
    };
    let mut prev = code(first);
    let mut out = vec![first];
    for b in chars {
        if matches!(b, b'H' | b'W') {
            continue;
        }
        let n = code(b);
        if n != 0 && n != prev {
            out.push(b'0' + n);
            if out.len() == 4 {
                break;
            }
        }
        prev = n;
    }
    out.resize(4, b'0');
    Ok(String::from_utf8(out).unwrap())
}
