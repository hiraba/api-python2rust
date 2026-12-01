//! Build map tile URLs.
//!
//! ```rust
//! use xyzservices_tile_url::{tile_url, Input};
//! let input: Input = serde_json::from_str(r##"{"template":"https://{s}.example.org/{z}/{x}/{y}{r}.png","x":3,"y":5,"z":4,"scale":"@2x","subdomains":["a","b"]}"##)?;
//! let result = tile_url(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""https://a.example.org/4/3/5@2x.png""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub template: String,
    pub x: u32,
    pub y: u32,
    pub z: u32,
    pub scale: String,
    pub subdomains: Vec<String>,
}

/// Expands x, y, z, r and s for a provider template with explicit tile coordinates, scale and one or more subdomains.
pub fn tile_url(input: &Input) -> Result<String, &'static str> {
    let mut text = input.template.as_str();
    let mut url = String::new();
    while let Some((prefix, remaining)) = text.split_once('{') {
        url.push_str(prefix);
        let (key, tail) = remaining.split_once('}').ok_or("unclosed placeholder")?;
        match key {
            "x" => url.push_str(&input.x.to_string()),
            "y" => url.push_str(&input.y.to_string()),
            "z" => url.push_str(&input.z.to_string()),
            "r" => url.push_str(&input.scale),
            "s" => url.push_str(input.subdomains.first().ok_or("expected a subdomain")?),
            _ => return Err("unknown placeholder"),
        };
        text = tail;
    }
    url.push_str(text);
    Ok(url)
}
