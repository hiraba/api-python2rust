//! Read CSS color channels.
//!
//! ```rust
//! use cssutils_color_channels::{color_channels, Input};
//! let input: Input = serde_json::from_str(r##"{"color":"rgba(21, 42, 84, 0.5)"}"##)?;
//! let result = color_channels(&input)?;
//! let expected: Vec<f64> = serde_json::from_str(r##"[21.0,42.0,84.0,0.5]"##)?;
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

/// Supports hexadecimal RGB, integer rgb(), decimal-alpha rgba() and transparent. Returns red, green, blue and opacity.
pub fn color_channels(input: &Input) -> Result<Vec<f64>, &'static str> {
    let s = input.color.trim().to_ascii_lowercase();
    if s == "transparent" {
        return Ok(vec![0.; 4]);
    }
    if let Some(h) = s.strip_prefix('#') {
        if !matches!(h.len(), 3 | 6) || !h.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("invalid hex color");
        }
        let w = h.len() / 3;
        let mut v = Vec::new();
        for i in 0..3 {
            let n = u8::from_str_radix(&h[i * w..(i + 1) * w], 16).unwrap();
            v.push(f64::from(if w == 1 { n * 17 } else { n }));
        }
        v.push(1.);
        return Ok(v);
    }
    let (name, args) = s.split_once('(').ok_or("expected RGB color")?;
    let parts: Vec<_> = args
        .strip_suffix(')')
        .ok_or("unclosed color")?
        .split(',')
        .map(str::trim)
        .collect();
    if !(name == "rgb" && parts.len() == 3 || name == "rgba" && parts.len() == 4) {
        return Err("invalid color components");
    }
    let mut v = Vec::new();
    for p in &parts[..3] {
        v.push(f64::from(
            p.parse::<u8>().map_err(|_| "invalid RGB component")?,
        ));
    }
    let alpha = parts
        .get(3)
        .map(|p| p.parse::<f64>())
        .transpose()
        .map_err(|_| "invalid alpha")?
        .unwrap_or(1.);
    if !(0.0..=1.0).contains(&alpha) {
        return Err("invalid alpha");
    }
    v.push(alpha);
    Ok(v)
}
