//! Encode an HTTP Basic credentials header.
//!
//! ```rust
//! use aiohttp_basic_auth::{encode, Input};
//! let input: Input = serde_json::from_str(r#"{"login":"demo","password":"example","encoding":"latin1"}"#)?;
//! let result = encode(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#""Basic ZGVtbzpleGFtcGxl""#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Encoding {
    #[serde(alias = "latin-1")]
    Latin1,
    #[default]
    #[serde(alias = "utf-8")]
    Utf8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub login: String,
    #[serde(default)]
    pub password: String,
    #[serde(default)]
    pub encoding: Encoding,
}

/// Defaults to UTF-8 and an empty password. Set encoding to latin1 for Latin-1. Colons are accepted in the password only. Supply sample credentials when trying the adapter.
pub fn encode(input: &Input) -> Result<String, &'static str> {
    use base64::{Engine, engine::general_purpose::STANDARD};
    if input.login.contains(':') {
        return Err("Login contains a colon");
    }
    let pair = format!("{}:{}", input.login, input.password);
    let bytes = match input.encoding {
        Encoding::Utf8 => pair.into_bytes(),
        Encoding::Latin1 => pair
            .chars()
            .map(|c| u8::try_from(u32::from(c)).map_err(|_| "Character outside Latin-1"))
            .collect::<Result<Vec<_>, _>>()?,
    };
    Ok(format!("Basic {}", STANDARD.encode(bytes)))
}
