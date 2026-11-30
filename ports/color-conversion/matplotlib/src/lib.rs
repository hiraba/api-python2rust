//! Convert normalized RGB and HSV triples using Matplotlib's channel conventions.
//!
//! ```rust
//! use matplotlib_colors::{convert, Direction, Input};
//! let batch = Input { direction: Direction::RgbToHsv, colors: vec![[1., 0., 0.]] };
//! assert_eq!(convert(&batch)?, [[0., 1., 1.]]);
//! # Ok::<(), &'static str>(())
//! ```
use serde::Deserialize;
#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    RgbToHsv,
    HsvToRgb,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub colors: Vec<[f64; 3]>,
    pub direction: Direction,
}

fn rgb_to_hsv([r, g, b]: [f64; 3]) -> [f64; 3] {
    let value = r.max(g).max(b);
    let range = value - r.min(g).min(b);
    if range == 0.0 {
        return [0.0, 0.0, value];
    }
    let hue = if value == r {
        (g - b) / range
    } else if value == g {
        2.0 + (b - r) / range
    } else {
        4.0 + (r - g) / range
    };
    [(hue / 6.0).rem_euclid(1.0), range / value, value]
}
fn hsv_to_rgb([h, s, v]: [f64; 3]) -> [f64; 3] {
    let sector = h * 6.0;
    let fraction = sector.fract();
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * fraction);
    let t = v * (1.0 - s * (1.0 - fraction));
    match sector as u8 % 6 {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}
pub fn convert(input: &Input) -> Result<Vec<[f64; 3]>, &'static str> {
    if input.colors.is_empty() && matches!(input.direction, Direction::RgbToHsv) {
        return Err("RGB input must contain at least one color");
    }
    input
        .colors
        .iter()
        .map(|&c| {
            if !c.iter().all(|v| (0.0..=1.0).contains(v)) {
                return Err("Channels must be finite values in [0, 1]");
            }
            Ok(match input.direction {
                Direction::RgbToHsv => rgb_to_hsv(c),
                Direction::HsvToRgb => hsv_to_rgb(c),
            })
        })
        .collect()
}
