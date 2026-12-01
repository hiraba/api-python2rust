//! Serialize an SVG polyline element.
//!
//! ```rust
//! use svgwrite_polyline::{polyline, Input};
//! let input: Input = serde_json::from_str(r##"{"points":[[0,0],[10,-2],[4,4]]}"##)?;
//! let result = polyline(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""<polyline points=\"0,0 10,-2 4,4\" />""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub points: Vec<[i64; 2]>,
}

/// Serializes ordered integer coordinate pairs into a standalone polyline element.
pub fn polyline(input: &Input) -> Result<String, &'static str> {
    if input.points.is_empty() {
        return Err("expected at least one point");
    }
    let points = input
        .points
        .iter()
        .map(|p| format!("{},{}", p[0], p[1]))
        .collect::<Vec<_>>()
        .join(" ");
    Ok(format!("<polyline points=\"{points}\" />"))
}
