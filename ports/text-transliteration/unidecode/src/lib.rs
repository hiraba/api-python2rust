//! Transliterate Unicode text to ASCII.
//!
//! ```rust
//! use unidecode_ascii::{transliterate, Input};
//! let input: Input = serde_json::from_str(r##"{"text":"Café 東京"}"##)?;
//! let result = transliterate(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""Cafe Dong Jing ""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn offset(row: &[u8; 8]) -> usize {
    u32::from_le_bytes(row[4..].try_into().unwrap()) as usize
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
}

/// Uses the pinned release’s character mappings with the default ignore policy for unmapped Unicode scalars. ASCII passes through unchanged.
pub fn transliterate(input: &Input) -> Result<String, &'static str> {
    const TABLE: &[u8] = include_bytes!("mapping.bin");
    let index_size = u32::from_le_bytes(TABLE[..4].try_into().unwrap()) as usize;
    let (index, data) = TABLE[4..].split_at(index_size);
    let (rows, _) = index.as_chunks::<8>();
    let mut result = String::new();
    for c in input.text.chars() {
        if c.is_ascii() {
            result.push(c);
            continue;
        }
        if let Ok(i) = rows.binary_search_by_key(&u32::from(c), |row| {
            u32::from_le_bytes(row[..4].try_into().unwrap())
        }) {
            let start = offset(&rows[i]);
            let end = offset(&rows[i + 1]);
            result.push_str(std::str::from_utf8(&data[start..end]).expect("table contains ASCII"));
        }
    }
    Ok(result)
}
