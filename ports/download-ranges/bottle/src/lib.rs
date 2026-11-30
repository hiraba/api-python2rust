//! Resolve HTTP byte ranges against a resource length.
//!
//! ```rust
//! use bottle_byte_ranges::{byte_ranges, Input};
//! let input: Input = serde_json::from_str(r#"{"header":"bytes=0-2,5-,-2","length":8}"#)?;
//! let result = byte_ranges(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[[0,3],[5,8],[6,8]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn decimal(s: &str) -> Option<i128> {
    let text = s.trim();
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(text.parse().unwrap_or(if text.starts_with('-') {
        i128::MIN
    } else {
        i128::MAX
    }))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub header: String,
    pub length: u64,
}

/// Supports open-ended, suffix and inclusive byte ranges with ASCII decimal bounds. Returns half-open intervals in input order, skipping unsatisfiable ranges.
pub fn byte_ranges(input: &Input) -> Result<Vec<[u64; 2]>, &'static str> {
    let mut result = Vec::new();
    let Some(spec) = input.header.strip_prefix("bytes=") else {
        return Ok(result);
    };
    let n = i128::from(input.length);
    for range in spec.split(',') {
        let Some((a, b)) = range.split_once('-') else {
            continue;
        };
        let (start, end) = if a.is_empty() {
            let Some(suffix) = decimal(b) else {
                continue;
            };
            (n.saturating_sub(suffix).max(0), n)
        } else {
            let Some(start) = decimal(a) else {
                continue;
            };
            let end = if b.is_empty() {
                n
            } else {
                let Some(end) = decimal(b) else {
                    continue;
                };
                end.saturating_add(1).min(n)
            };
            (start, end)
        };
        if 0 <= start && start < end && end <= n {
            result.push([start as u64, end as u64]);
        }
    }
    Ok(result)
}
