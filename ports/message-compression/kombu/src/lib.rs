//! Decompress zlib message bodies.
//!
//! ```rust
//! use kombu_inflate::{decompress, Input};
//! let input: Input = serde_json::from_str(r#"{"body":[120,156,203,200,4,0,1,59,0,210]}"#)?;
//! let result = decompress(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r#"[104,105]"#)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub body: Vec<u8>,
}

/// Accepts one zlib stream as a byte array. Output is limited to 1 MiB.
pub fn decompress(input: &Input) -> Result<Vec<u8>, &'static str> {
    use flate2::{Decompress, FlushDecompress, Status};
    const LIMIT: usize = 1 << 20;
    let mut decoder = Decompress::new(true);
    let mut output = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        let start = decoder.total_in() as usize;
        let written = decoder.total_out();
        let status = decoder
            .decompress(&input.body[start..], &mut chunk, FlushDecompress::None)
            .map_err(|_| "Invalid zlib data")?;
        let count = (decoder.total_out() - written) as usize;
        if output.len() + count > LIMIT {
            return Err("Decompressed body exceeds 1 MiB");
        }
        output.extend_from_slice(&chunk[..count]);
        if status == Status::StreamEnd {
            return Ok(output);
        }
        if count == 0 && decoder.total_in() as usize == start {
            return Err("Incomplete zlib stream");
        }
    }
}
