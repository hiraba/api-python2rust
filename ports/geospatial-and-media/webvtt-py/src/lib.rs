//! Read plain WebVTT cues.
//!
//! ```rust
//! use webvtt_py_cue_text::{cue_text, Input};
//! let input: Input = serde_json::from_str(r##"{"source":"WEBVTT\n\nintro\n00:00:01.250 --> 00:00:03.000\nHello\nworld\n"}"##)?;
//! let result = cue_text(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[["intro","00:00:01.250","00:00:03.000","Hello\nworld"]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

pub type Cue = (Option<String>, String, String, String);
fn timestamp(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 12
        && b[2] == b':'
        && b[5] == b':'
        && b[8] == b'.'
        && b.iter()
            .enumerate()
            .all(|(i, c)| matches!(i, 2 | 5 | 8) || c.is_ascii_digit())
        && b[3] < b'6'
        && b[6] < b'6'
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub source: String,
}

/// Reads a WEBVTT header and timestamped cues with an optional identifier and multiline plain text. Timestamps use HH:MM:SS.mmm.
pub fn cue_text(input: &Input) -> Result<Vec<Cue>, &'static str> {
    let normalized = input.source.replace("\r\n", "\n");
    let mut blocks = normalized.trim_end_matches('\n').split("\n\n");
    if blocks.next() != Some("WEBVTT") {
        return Err("expected WEBVTT header");
    }
    let mut result = Vec::new();
    for block in blocks.filter(|s| !s.is_empty()) {
        let mut lines = block.lines();
        let first = lines.next().ok_or("empty cue")?;
        let (id, timing) = if first.contains(" --> ") {
            (None, first)
        } else {
            (
                Some(first.to_owned()),
                lines.next().ok_or("missing cue time")?,
            )
        };
        let (a, b) = timing.split_once(" --> ").ok_or("invalid timing")?;
        if !timestamp(a) || !timestamp(b) || a > b {
            return Err("invalid cue time range");
        }
        let text = lines.collect::<Vec<_>>().join("\n");
        if text.is_empty() || text.contains(['<', '>']) {
            return Err("expected plain cue text");
        }
        result.push((id, a.to_owned(), b.to_owned(), text));
    }
    Ok(result)
}
