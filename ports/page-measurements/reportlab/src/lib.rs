//! Convert page measurements into typographic points.
//!
//! ```rust
//! use reportlab_length::{to_points, Input};
//! let input: Input = serde_json::from_str(r#"{"length":"25.4mm"}"#)?;
//! let result = to_points(&input)?;
//! assert!((result - 72.0).abs() < 1e-10);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub length: String,
}

/// Accepts finite decimal numbers with cm, in, pt, i, mm or pica suffixes; a bare number already denotes points.
pub fn to_points(input: &Input) -> Result<f64, &'static str> {
    let mut number = input.length.as_str();
    let mut factor = 1.0;
    for (suffix, scale) in [
        ("cm", 72.0 / 2.54),
        ("in", 72.0),
        ("pt", 1.0),
        ("i", 72.0),
        ("mm", 72.0 / 2.54 * 0.1),
        ("pica", 12.0),
    ] {
        if let Some(text) = number.strip_suffix(suffix) {
            number = text;
            factor = scale;
            break;
        }
    }
    let value = number.trim().parse::<f64>().map_err(|_| "Invalid length")? * factor;
    if !value.is_finite() {
        return Err("Expected finite length");
    }
    Ok(value)
}
