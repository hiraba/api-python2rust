//! Intersect PDF bounding boxes.
//!
//! ```rust
//! use pdfplumber_box_overlap::{box_overlap, Input};
//! let input: Input = serde_json::from_str(r##"{"first":[0,0,5,4],"second":[3,1,7,5]}"##)?;
//! let result = box_overlap(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[3.0,1.0,5.0,4.0]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub first: [f64; 4],
    pub second: [f64; 4],
}

/// Includes shared edges and returns null when the boxes only touch at a corner or are disjoint.
pub fn box_overlap(input: &Input) -> Result<Option<[f64; 4]>, &'static str> {
    let [l, t, r, b] = input.first;
    let [x, y, z, w] = input.second;
    if l > r || t > b || x > z || y > w {
        return Err("inverted bounding box");
    }
    let overlap = [l.max(x), t.max(y), r.min(z), b.min(w)];
    let dx = overlap[2] - overlap[0];
    let dy = overlap[3] - overlap[1];
    Ok((dx >= 0. && dy >= 0. && (dx > 0. || dy > 0.)).then_some(overlap))
}
