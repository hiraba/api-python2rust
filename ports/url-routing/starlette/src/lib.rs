//! Match literals and Starlette string, path, integer, UUID and float converters.
//!
//! ```rust
//! use starlette_routes::{match_path, Input};
//! let input: Input = serde_json::from_str(r###"{"template":"/books/{id:int}","path":"/books/42"}"###)?;
//! let result = match_path(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use regex::Regex;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::sync::LazyLock;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub template: String,
    pub path: String,
}
pub fn match_path(input: &Input) -> Result<Option<Map<String, Value>>, &'static str> {
    static PARAM: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\{([a-zA-Z_][a-zA-Z_0-9]*)(?::([a-zA-Z_][a-zA-Z_0-9]*))?\}").unwrap()
    });
    if input.template.len() > 4096 || !input.template.starts_with('/') {
        return Err("Expected a URL template of at most 4096 bytes starting with /");
    }
    let mut pattern = "^".to_owned();
    let mut index = 0;
    let mut fields = Vec::new();
    for cap in PARAM.captures_iter(&input.template) {
        let m = cap.get(0).unwrap();
        pattern.push_str(&regex::escape(&input.template[index..m.start()]));
        let field = cap.get(1).unwrap().as_str();
        let kind = cap.get(2).map_or("str", |v| v.as_str());
        let part = match kind {
            "str" => "[^/]+",
            "int" => "[0-9]+",
            "float" => "[0-9]+(?:\\.[0-9]+)?",
            "path" => ".*",
            "uuid" => {
                "[a-fA-F0-9]{8}-?[a-fA-F0-9]{4}-?[a-fA-F0-9]{4}-?[a-fA-F0-9]{4}-?[a-fA-F0-9]{12}"
            }
            _ => return Err("Unknown converter"),
        };
        pattern.push_str(&format!("(?P<{field}>{part})"));
        fields.push((field, kind));
        index = m.end();
    }
    pattern.push_str(&regex::escape(&input.template[index..]));
    pattern.push_str(r"\z");
    let regex = Regex::new(&pattern).map_err(|_| "Invalid or duplicate route parameter")?;
    let Some(matches) = regex.captures(&input.path) else {
        return Ok(None);
    };
    let mut params = Map::new();
    for (name, kind) in fields {
        let raw = &matches[name];
        let value = match kind {
            "int" => json!(raw.parse::<u64>().map_err(|_| "Integer exceeds u64")?),
            "float" => serde_json::Number::from_f64(raw.parse().map_err(|_| "Invalid float")?)
                .ok_or("Nonfinite float")?
                .into(),
            "uuid" => {
                let h = raw.replace('-', "").to_ascii_lowercase();
                json!(format!(
                    "{}-{}-{}-{}-{}",
                    &h[..8],
                    &h[8..12],
                    &h[12..16],
                    &h[16..20],
                    &h[20..]
                ))
            }
            _ => json!(raw),
        };
        params.insert(name.into(), value);
    }
    Ok(Some(params))
}
