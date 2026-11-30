//! Parse CPU and memory quantities as exact decimals.
//!
//! ```rust
//! use kubernetes_quantity::{quantity, Input};
//! let input: Input = serde_json::from_str(r#"{"text":"1.5Gi"}"#)?;
//! let result = quantity(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""1610612736""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub text: String,
}

/// Fixed-point input up to nine significant digits and nine fractional places with standard decimal or binary SI suffixes. Returns a normalized decimal string.
pub fn quantity(input: &Input) -> Result<String, &'static str> {
    let boundary = input
        .text
        .find(|c: char| c.is_ascii_alphabetic())
        .unwrap_or(input.text.len());
    let (literal, unit) = input.text.split_at(boundary);
    let (scale, shift): (u128, i32) = match unit {
        "" => (1, 0),
        "n" => (1, -9),
        "u" => (1, -6),
        "m" => (1, -3),
        "k" | "K" => (1, 3),
        "M" => (1, 6),
        "G" => (1, 9),
        "T" => (1, 12),
        "P" => (1, 15),
        "E" => (1, 18),
        "Ki" => (1 << 10, 0),
        "Mi" => (1 << 20, 0),
        "Gi" => (1 << 30, 0),
        "Ti" => (1 << 40, 0),
        "Pi" => (1 << 50, 0),
        "Ei" => (1 << 60, 0),
        _ => return Err("Unsupported suffix"),
    };
    let unsigned = literal.strip_prefix(['+', '-']).unwrap_or(literal);
    let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    if fraction.len() > 9
        || !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|b| b.is_ascii_digit())
        || (whole.is_empty() && fraction.is_empty())
    {
        return Err("Invalid fixed-point quantity");
    }
    let digits = format!("{whole}{fraction}");
    let significant = digits.trim_start_matches('0');
    if significant.is_empty() {
        return Ok("0".into());
    }
    if significant.len() > 9 {
        return Err("Quantity exceeds nine significant digits");
    }
    let mut out = (significant
        .parse::<u128>()
        .map_err(|_| "Invalid quantity")?
        * scale)
        .to_string();
    let places = fraction.len() as i32 - shift;
    if places <= 0 {
        out.push_str(&"0".repeat((-places) as usize));
    } else {
        let places = places as usize;
        if out.len() <= places {
            out = format!("{}{}", "0".repeat(places + 1 - out.len()), out);
        }
        out.insert(out.len() - places, '.');
        out = out.trim_end_matches('0').trim_end_matches('.').to_owned();
    }
    if literal.starts_with('-') {
        out.insert(0, '-');
    }
    Ok(out)
}
