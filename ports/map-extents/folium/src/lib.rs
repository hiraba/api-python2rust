//! Find bounds of nested map coordinates.
//!
//! ```rust
//! use folium_bounds::{bounds, Input};
//! let input: Input = serde_json::from_str(r#"{"locations":[[[139,35],[140,37]],[[138,36]]],"lonlat":true}"#)?;
//! let result = bounds(&input)?;
//! assert_eq!(result, [[Some(35.0), Some(138.0)], [Some(37.0), Some(140.0)]]);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub locations: serde_json::Value,
    pub lonlat: bool,
}

/// Accepts nested coordinate arrays with numeric pairs or triples. Set lonlat to exchange output axes. Empty input returns null bounds.
pub fn bounds(input: &Input) -> Result<[[Option<f64>; 2]; 2], &'static str> {
    let mut result = [[None::<f64>; 2]; 2];
    let mut stack = vec![&input.locations];
    while let Some(item) = stack.pop() {
        let values = item.as_array().ok_or("Expected coordinate arrays")?;
        if values.first().is_some_and(serde_json::Value::is_number) {
            if !(2..=3).contains(&values.len()) || values.iter().any(|v| !v.is_number()) {
                return Err("Expected a numeric pair or triple");
            }
            for axis in 0..2 {
                let val = values[if input.lonlat { 1 - axis } else { axis }]
                    .as_f64()
                    .ok_or("Invalid coordinate")?;
                result[0][axis] = Some(result[0][axis].map_or(val, |a| a.min(val)));
                result[1][axis] = Some(result[1][axis].map_or(val, |a| a.max(val)));
            }
        } else {
            stack.extend(values);
        }
    }
    Ok(result)
}
