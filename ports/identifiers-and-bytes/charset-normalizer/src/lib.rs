//! Identify Unicode byte order marks and encoding signatures.
//!
//! ```rust
//! use charset_normalizer_byte_order_mark::{byte_order_mark, Input};
//! let input: Input = serde_json::from_str(r##"{"data":[255,254,0,0,97]}"##)?;
//! let result = byte_order_mark(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["utf_32",[255,254,0,0]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

const MARKS: &[(&str, &[u8])] = &[
    ("utf_8", &[239, 187, 191]),
    ("utf_7", b"+/v8"),
    ("utf_7", b"+/v9"),
    ("utf_7", b"+/v+"),
    ("utf_7", b"+/v/"),
    ("gb18030", &[132, 49, 149, 51]),
    ("utf_32", &[0, 0, 254, 255]),
    ("utf_32", &[255, 254, 0, 0]),
    ("utf_16", &[254, 255]),
    ("utf_16", &[255, 254]),
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub data: Vec<u8>,
}

/// Returns the pinned upstream encoding name and matched bytes, including UTF-7 and GB18030 signatures.
pub fn byte_order_mark(input: &Input) -> Result<(Option<&'static str>, Vec<u8>), &'static str> {
    for &(name, mark) in MARKS {
        if input.data.starts_with(mark) {
            return Ok((Some(name), mark.to_vec()));
        }
    }
    Ok((None, Vec::new()))
}
