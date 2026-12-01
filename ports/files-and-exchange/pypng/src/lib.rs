//! Decode grayscale PNG scanlines.
//!
//! ```rust
//! use pypng_gray_pixels::{gray_pixels, Input};
//! let input: Input = serde_json::from_str(r##"{"data":[137,80,78,71,13,10,26,10,0,0,0,13,73,72,68,82,0,0,0,2,0,0,0,2,8,0,0,0,0,87,221,82,248,0,0,0,14,73,68,65,84,120,156,99,96,112,96,104,248,15,0,3,5,1,192,78,51,91,233,0,0,0,0,73,69,78,68,174,66,96,130]}"##)?;
//! let result = gray_pixels(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[[0,64],[128,255]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub data: Vec<u8>,
}

/// Reads 8-bit grayscale PNG images without alpha, returning one row of sample bytes per scanline. The output is capped at four million pixels.
pub fn gray_pixels(input: &Input) -> Result<Vec<Vec<u8>>, &'static str> {
    let decoder = png::Decoder::new(std::io::Cursor::new(&input.data));
    let mut reader = decoder.read_info().map_err(|_| "invalid PNG")?;
    let info = reader.info();
    if info.color_type != png::ColorType::Grayscale
        || info.bit_depth != png::BitDepth::Eight
        || info.animation_control.is_some()
        || u64::from(info.width) * u64::from(info.height) > 4_000_000
    {
        return Err("expected a static 8-bit grayscale PNG within size limit");
    }
    let width = info.width as usize;
    let mut bytes = vec![0; reader.output_buffer_size().ok_or("invalid output size")?];
    let frame = reader
        .next_frame(&mut bytes)
        .map_err(|_| "invalid pixel data")?;
    Ok(bytes[..frame.buffer_size()]
        .chunks_exact(width)
        .map(|row| row.to_vec())
        .collect())
}
