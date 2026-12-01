//! Count interval classes in a chord.
//!
//! ```rust
//! use music21_interval_vector::{interval_vector, Input};
//! let input: Input = serde_json::from_str(r##"{"pitches":[60,64,67]}"##)?;
//! let result = interval_vector(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[0,0,1,1,1,0]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub pitches: Vec<u8>,
}

/// Uses MIDI pitches 0–127, merges octave-equivalent pitch classes and returns counts for interval classes one through six.
pub fn interval_vector(input: &Input) -> Result<[u8; 6], &'static str> {
    let mut used = [false; 12];
    for &pitch in &input.pitches {
        if pitch > 127 {
            return Err("invalid MIDI pitch");
        }
        used[usize::from(pitch % 12)] = true;
    }
    let mut counts = [0; 6];
    for (i, &present) in used.iter().enumerate() {
        if present {
            for (j, &other) in used.iter().enumerate().skip(i + 1) {
                if other {
                    let delta = j - i;
                    counts[delta.min(12 - delta) - 1] += 1;
                }
            }
        }
    }
    Ok(counts)
}
