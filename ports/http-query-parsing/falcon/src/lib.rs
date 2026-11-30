//! Decode query fields and comma-separated values.
//!
//! ```rust
//! use falcon_query::{parse_query, Input};
//! let input: Input = serde_json::from_str(r#"{"query":"tag=a%2Cb,c&tag=%E8%8C%B6&empty=","keep_blank":false,"csv":true}"#)?;
//! let result = parse_query(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"{"tag":["a,b","c","茶"]}"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn decode(s: &str) -> String {
    percent_encoding::percent_decode_str(&s.replace('+', " "))
        .decode_utf8_lossy()
        .into_owned()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub query: String,
    pub keep_blank: bool,
    pub csv: bool,
}

/// Preserves repeated values and distinguishes literal commas from %2C. Options control blank values and CSV splitting. UTF-8 percent decoding uses replacement characters on malformed bytes.
pub fn parse_query(
    input: &Input,
) -> Result<serde_json::Map<String, serde_json::Value>, &'static str> {
    use serde_json::{Map, Value};
    let mut fields = Map::new();
    for pair in input.query.split('&') {
        let (key, raw) = pair.split_once('=').unwrap_or((pair, ""));
        if raw.is_empty() && (!input.keep_blank || key.is_empty()) {
            continue;
        }
        let key = decode(key);
        let csv = input.csv && raw.contains(',');
        let values: Vec<_> = if csv {
            raw.split(',')
                .filter(|v| input.keep_blank || !v.is_empty())
                .map(|v| Value::String(decode(v)))
                .collect()
        } else {
            vec![Value::String(decode(raw))]
        };
        match fields.entry(key) {
            serde_json::map::Entry::Vacant(slot) => {
                if csv {
                    slot.insert(Value::Array(values));
                } else {
                    slot.insert(values.into_iter().next().unwrap());
                }
            }
            serde_json::map::Entry::Occupied(mut slot) => {
                let value = slot.get_mut();
                if !value.is_array() {
                    *value = Value::Array(vec![value.take()]);
                }
                value.as_array_mut().unwrap().extend(values);
            }
        }
    }
    Ok(fields)
}
