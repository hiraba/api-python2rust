//! Compose SRT subtitle files.
//!
//! ```rust
//! use srt_subtitle_file::{subtitle_file, Input};
//! let input: Input = serde_json::from_str(r##"{"cues":[[1,1250,3050,"hello\nworld"]]}"##)?;
//! let result = subtitle_file(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""1\n00:00:01,250 --> 00:00:03,050\nhello\nworld\n\n""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn timestamp(ms: u64) -> String {
    format!(
        "{:02}:{:02}:{:02},{:03}",
        ms / 3600000,
        ms / 60000 % 60,
        ms / 1000 % 60,
        ms % 1000
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub cues: Vec<(u32, u64, u64, String)>,
}

/// Preserves the supplied index and sequence, supports nonnegative millisecond times below 100 hours and plain multiline captions.
pub fn subtitle_file(input: &Input) -> Result<String, &'static str> {
    let mut out = String::new();
    for (i, start, end, text) in &input.cues {
        if start > end
            || *end >= 360000000
            || text.is_empty()
            || text.contains('\r')
            || text.contains("\n\n")
            || text.starts_with('\n')
            || text.ends_with('\n')
        {
            return Err("invalid cue");
        }
        out.push_str(&format!(
            "{i}\n{} --> {}\n{text}\n\n",
            timestamp(*start),
            timestamp(*end)
        ));
    }
    Ok(out)
}
