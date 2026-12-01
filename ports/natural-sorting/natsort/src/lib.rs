//! Sort filenames by embedded integer values.
//!
//! ```rust
//! use natsort_integers::{natural_sort, Input};
//! let input: Input = serde_json::from_str(r##"{"values":["file10","file2","file01","file1"]}"##)?;
//! let result = natural_sort(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["file01","file1","file2","file10"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Part<'a> {
    Number(usize, &'a str),
    Text(&'a str),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub values: Vec<String>,
}

/// Uses stable case-sensitive sorting of ASCII strings and unsigned digit runs of at most 128 digits. Leading zeroes compare equally.
pub fn natural_sort(input: &Input) -> Result<Vec<&str>, &'static str> {
    let mut values = Vec::new();
    for value in &input.values {
        if !value.is_ascii() {
            return Err("expected ASCII strings");
        }
        let mut key = Vec::new();
        let mut rest = value.as_str();
        while !rest.is_empty() {
            let digits = rest.as_bytes()[0].is_ascii_digit();
            let n = rest
                .bytes()
                .take_while(|b| b.is_ascii_digit() == digits)
                .count();
            let (part, next) = rest.split_at(n);
            if digits {
                if n > 128 {
                    return Err("digit run exceeds 128 characters");
                }
                let number = part.trim_start_matches('0');
                key.push(Part::Number(number.len(), number));
            } else {
                key.push(Part::Text(part));
            }
            rest = next;
        }
        values.push((key, value.as_str()));
    }
    values.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(values.into_iter().map(|(_, value)| value).collect())
}
