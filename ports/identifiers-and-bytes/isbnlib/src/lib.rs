//! Convert ISBN-10 to ISBN-13.
//!
//! ```rust
//! use isbnlib_isbn13::{isbn13, Input};
//! let input: Input = serde_json::from_str(r##"{"isbn":"0-306-40615-2"}"##)?;
//! let result = isbn13(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""9780306406157""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub isbn: String,
}

/// Validates the ISBN-10 checksum, accepts hyphens and spaces, and returns an empty string for an invalid number.
pub fn isbn13(input: &Input) -> Result<String, &'static str> {
    let s = input.isbn.replace([' ', '-'], "");
    let b = s.as_bytes();
    if b.len() == 13
        && (s.starts_with("978") || s.starts_with("979"))
        && b.iter().all(u8::is_ascii_digit)
    {
        let checksum: u32 = b
            .iter()
            .enumerate()
            .map(|(i, c)| u32::from(c - b'0') * if i % 2 == 0 { 1 } else { 3 })
            .sum();
        return Ok(if checksum.is_multiple_of(10) {
            s
        } else {
            String::new()
        });
    }
    if b.len() != 10 || !b[..9].iter().all(u8::is_ascii_digit) {
        return Ok(String::new());
    }
    let last = match b[9] {
        b'X' | b'x' => 10,
        c if c.is_ascii_digit() => c - b'0',
        _ => return Ok(String::new()),
    };
    let sum = b[..9]
        .iter()
        .enumerate()
        .map(|(i, c)| (10 - i) * usize::from(c - b'0'))
        .sum::<usize>()
        + usize::from(last);
    if !sum.is_multiple_of(11) {
        return Ok(String::new());
    }
    let mut prefix = format!("978{}", &s[..9]);
    let total = prefix
        .bytes()
        .enumerate()
        .map(|(i, c)| u32::from(c - b'0') * if i % 2 == 0 { 1 } else { 3 })
        .sum::<u32>();
    prefix.push(char::from(b'0' + ((10 - total % 10) % 10) as u8));
    Ok(prefix)
}
