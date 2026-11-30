//! Decode TOML into JSON, representing local dates and times with TOML timestamp strings.
//!
//! ```rust
//! use tomli_read::{loads, Input};
//! let input: Input = serde_json::from_str(r###"{"text":"[app]\nports = [8000, 8001]"}"###)?;
//! let result = loads(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;
use serde_json::{Number, Value};
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
}
fn convert(v: toml::Value) -> Result<Value, &'static str> {
    use toml::Value as T;
    Ok(match v {
        T::String(s) => s.into(),
        T::Integer(n) => n.into(),
        T::Boolean(b) => b.into(),
        T::Float(n) => Number::from_f64(n)
            .ok_or("Nonfinite TOML floats cannot be represented in JSON")?
            .into(),
        T::Datetime(d) => d.to_string().into(),
        T::Array(a) => Value::Array(a.into_iter().map(convert).collect::<Result<_, _>>()?),
        T::Table(t) => Value::Object(
            t.into_iter()
                .map(|(k, v)| Ok((k, convert(v)?)))
                .collect::<Result<_, &str>>()?,
        ),
    })
}
pub fn loads(i: &Input) -> Result<Value, &'static str> {
    let t: toml::Table = toml::from_str(&i.text).map_err(|_| "Invalid TOML document")?;
    convert(toml::Value::Table(t))
}
