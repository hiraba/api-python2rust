//! Reorder named image axes and insert singleton axes.
//!
//! ```rust
//! use tifffile_transpose::{transpose, Input};
//! let input: Input = serde_json::from_str(r#"{"data":[1,2,3,4,5,6],"shape":[2,3],"axes":"YX","target":"XYC"}"#)?;
//! let result = transpose(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"{"shape":[3,2,1],"data":[1,4,2,5,3,6]}"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(serde::Serialize)]
pub struct Layout {
    pub shape: Vec<usize>,
    pub data: Vec<i64>,
}
fn unique(axes: &[u8]) -> bool {
    axes.iter()
        .enumerate()
        .all(|(i, a)| a.is_ascii_alphabetic() && !axes[..i].contains(a))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub data: Vec<i64>,
    pub shape: Vec<usize>,
    pub axes: String,
    pub target: String,
}

/// Supply flat row-major integer data, its shape and unique ASCII axis letters. The target must contain every input axis and may add axes of size one. At most 16 axes.
pub fn transpose(input: &Input) -> Result<Layout, &'static str> {
    let source = input.axes.as_bytes();
    let target = input.target.as_bytes();
    if source.len() != input.shape.len()
        || target.len() > 16
        || !unique(source)
        || !unique(target)
        || source.iter().any(|a| !target.contains(a))
    {
        return Err("Invalid axes");
    }
    let mut count = 1usize;
    let mut strides = vec![0; source.len()];
    for (i, &size) in input.shape.iter().enumerate().rev() {
        strides[i] = count;
        count = count.checked_mul(size).ok_or("Shape overflow")?;
    }
    if count != input.data.len() {
        return Err("Shape disagrees with data length");
    }
    let mapping: Vec<_> = target
        .iter()
        .map(|a| source.iter().position(|x| x == a))
        .collect();
    let shape: Vec<_> = mapping
        .iter()
        .map(|idx| idx.map_or(1, |i| input.shape[i]))
        .collect();
    let mut data = Vec::with_capacity(count);
    for index in 0..count {
        let mut remaining = index;
        let mut offset = 0;
        for (axis, &size) in mapping.iter().zip(&shape).rev() {
            if let Some(src) = axis {
                offset += (remaining % size) * strides[*src];
            }
            remaining /= size;
        }
        data.push(input.data[offset]);
    }
    Ok(Layout { shape, data })
}
