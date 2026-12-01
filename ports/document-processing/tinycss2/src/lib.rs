//! Parse CSS3 hexadecimal colors.
//!
//! ```rust
//! use tinycss2_hex_color::{hex_color, Input};
//! let input: Input = serde_json::from_str(r##"{"color":"#aBc"}"##)?;
//! let result = hex_color(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[0.6666666666666666,0.7333333333333333,0.8,1.0]"##)?;
//! assert_eq!(result.len(), expected.len());
//! assert!(result.iter().zip(expected).all(|(a,b)| (a-b).abs() <= 1e-12 * b.abs().max(1.0)));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub color: String,
}

/// Returns normalized RGBA channels for three- or six-digit hex colors and the transparent keyword.
pub fn hex_color(input: &Input) -> Result<Vec<f64>, &'static str> {
    let color = input.color.trim();
    if color.eq_ignore_ascii_case("transparent") {
        return Ok(vec![0.; 4]);
    }
    let s = color.strip_prefix('#').ok_or("expected hex color")?;
    if !matches!(s.len(), 3 | 6) || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("invalid hex color");
    }
    let width = s.len() / 3;
    let mut v = Vec::new();
    for i in 0..3 {
        let x = u8::from_str_radix(&s[i * width..(i + 1) * width], 16).unwrap();
        v.push(f64::from(if width == 1 { x * 17 } else { x }) / 255.);
    }
    v.push(1.);
    Ok(v)
}
