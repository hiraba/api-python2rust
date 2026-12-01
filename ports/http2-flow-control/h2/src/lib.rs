//! Calculate HTTP/2 receive-window updates.
//!
//! ```rust
//! use h2_window_updates::{window_updates, Input};
//! let input: Input = serde_json::from_str(r##"{"initial":10,"chunks":[2,2,2,4]}"##)?;
//! let result = window_updates(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[[0,8],[0,6],[6,10],[0,6]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub initial: u32,
    pub chunks: Vec<u32>,
}

/// Consumes and then processes each chunk in sequence. Returns the suggested increment and remaining window after each chunk. The initial window ranges from 1 to 2147483647.
pub fn window_updates(input: &Input) -> Result<Vec<(Option<u32>, u32)>, &'static str> {
    if input.initial == 0 || input.initial > 0x7fff_ffff {
        return Err("invalid initial window");
    }
    let mut window = input.initial;
    let mut pending = 0;
    let mut updates = Vec::new();
    for &chunk in &input.chunks {
        window = window
            .checked_sub(chunk)
            .ok_or("chunk exceeds available window")?;
        pending += chunk;
        let increment = if pending == 0 {
            None
        } else if (window == 0 && pending > 1024.min(input.initial / 4))
            || pending >= input.initial / 2
        {
            let added = pending.min(input.initial - window);
            pending = 0;
            window += added;
            Some(added)
        } else {
            Some(0)
        };
        updates.push((increment, window));
    }
    Ok(updates)
}
