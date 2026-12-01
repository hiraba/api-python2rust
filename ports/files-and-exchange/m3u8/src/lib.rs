//! Read an HLS media segment list.
//!
//! ```rust
//! use m3u8_media_segments::{media_segments, Input};
//! let input: Input = serde_json::from_str(r##"{"playlist":"#EXTM3U\n#EXTINF:3.5,Opening\nintro.ts\n#EXTINF:6.0,Tea\ntea.ts\n#EXT-X-ENDLIST"}"##)?;
//! let result = media_segments(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[[3.5,"Opening","intro.ts"],[6.0,"Tea","tea.ts"]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub playlist: String,
}

/// Pairs EXTINF durations and titles with the following URI in simple media playlists. Other comment lines are skipped.
pub fn media_segments(input: &Input) -> Result<Vec<(f64, String, String)>, &'static str> {
    let mut lines = input.playlist.lines().map(str::trim);
    if lines.next() != Some("#EXTM3U") {
        return Err("expected EXTM3U");
    }
    let mut out = Vec::new();
    let mut info = None;
    for line in lines {
        if let Some(v) = line.strip_prefix("#EXTINF:") {
            if info.is_some() {
                return Err("missing segment URI");
            }
            let (d, title) = v.split_once(',').ok_or("expected duration,title")?;
            let d = d.parse::<f64>().map_err(|_| "invalid duration")?;
            if !d.is_finite() || d < 0. {
                return Err("invalid duration");
            }
            info = Some((d, title.to_owned()));
        } else if !line.starts_with('#') && !line.is_empty() {
            let (d, title) = info.take().ok_or("missing EXTINF")?;
            out.push((d, title, line.to_owned()));
        }
    }
    if info.is_some() {
        return Err("missing final URI");
    }
    Ok(out)
}
