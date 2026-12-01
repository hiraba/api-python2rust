//! Serialize multipart text fields.
//!
//! ```rust
//! use toolbelt_multipart::{multipart_body, Input};
//! let input: Input = serde_json::from_str(r##"{"boundary":"Demo42","fields":[["title","日本語"],["tag","rust"]]}"##)?;
//! let result = multipart_body(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""--Demo42\r\nContent-Disposition: form-data; name=\"title\"\r\n\r\n日本語\r\n--Demo42\r\nContent-Disposition: form-data; name=\"tag\"\r\n\r\nrust\r\n--Demo42--\r\n""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub boundary: String,
    pub fields: Vec<(String, String)>,
}

/// Builds a UTF-8 multipart body with an explicit ASCII alphanumeric boundary, ordered text fields and simple ASCII field names. Repeated names are preserved.
pub fn multipart_body(input: &Input) -> Result<String, &'static str> {
    use std::fmt::Write;
    if input.boundary.is_empty()
        || input.boundary.len() > 70
        || !input.boundary.bytes().all(|b| b.is_ascii_alphanumeric())
    {
        return Err("expected a 1–70 character alphanumeric boundary");
    }
    let mut body = String::new();
    for (name, value) in &input.fields {
        if name.is_empty()
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b))
        {
            return Err("unsupported field name");
        }
        write!(
            body,
            "--{}\r\nContent-Disposition: form-data; name=\"{}\"\r\n\r\n{}\r\n",
            input.boundary, name, value
        )
        .unwrap();
    }
    write!(body, "--{}--\r\n", input.boundary).unwrap();
    Ok(body)
}
