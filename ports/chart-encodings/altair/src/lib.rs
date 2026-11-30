//! Parse Vega-Lite field shorthand.
//!
//! ```rust
//! use altair_shorthand::{parse, Input};
//! let input: Input = serde_json::from_str(r#"{"shorthand":"mean(price):Q"}"#)?;
//! let result = parse(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"{"aggregate":"mean","field":"price","type":"quantitative"}"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub shorthand: String,
}

/// Supports plain fields, Q/N/O/T/G types, count, sum, mean, median, min, max, and year, month, day, date, yearmonth time units. Field names exclude colons, parentheses and backslashes.
pub fn parse(input: &Input) -> Result<std::collections::BTreeMap<String, String>, &'static str> {
    let mut result = std::collections::BTreeMap::new();
    let (expression, kind) = input
        .shorthand
        .rsplit_once(':')
        .map_or((input.shorthand.as_str(), None), |(a, b)| (a, Some(b)));
    if let Some(kind) = kind {
        let label = match kind {
            "Q" => "quantitative",
            "N" => "nominal",
            "O" => "ordinal",
            "T" => "temporal",
            "G" => "geojson",
            _ => return Err("Unsupported field type"),
        };
        result.insert("type".into(), label.into());
    }
    let field = if let Some((operation, arg)) = expression.split_once('(') {
        let arg = arg.strip_suffix(')').ok_or("Unclosed operation")?;
        let key = match operation {
            "count" | "sum" | "mean" | "median" | "min" | "max" => "aggregate",
            "year" | "month" | "day" | "date" | "yearmonth" => "timeUnit",
            _ => return Err("Unsupported operation"),
        };
        if arg.is_empty() && operation != "count" {
            return Err("Missing field");
        }
        result.insert(key.into(), operation.into());
        arg
    } else {
        expression
    };
    if field.contains([':', '\\', '(', ')'])
        || (field.is_empty() && !result.contains_key("aggregate"))
    {
        return Err("Unsupported field name");
    }
    if !field.is_empty() {
        result.insert("field".into(), field.into());
    }
    Ok(result)
}
