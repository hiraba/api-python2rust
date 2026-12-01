//! Encode MIDI tuning frequencies.
//!
//! ```rust
//! use midiutil_tuning_bytes::{tuning_bytes, Input};
//! let input: Input = serde_json::from_str(r##"{"frequency":450}"##)?;
//! let result = tuning_bytes(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[69,49,102]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub frequency: f64,
}

/// Returns the MIDI note and 14-bit fractional semitone for frequencies within MIDI notes 0 to 127.
pub fn tuning_bytes(input: &Input) -> Result<[u8; 3], &'static str> {
    let note = 69.0 + 12.0 * (input.frequency / 440.0).log2();
    if !(0.0..128.0).contains(&note) {
        return Err("outside MIDI range");
    }
    let integer = note.trunc();
    let lower = 440.0 * 2.0_f64.powf((integer - 69.0) / 12.0);
    let cents =
        (1200.0 * (input.frequency / lower).log2() / 100.0 * 16384.0).round_ties_even() as i32;
    let high = (cents >> 7).clamp(0, 127);
    let mut low = (cents - (high << 7)).clamp(0, 127);
    if integer == 127.0 && high == 127 && low == 127 {
        low = 126;
    }
    Ok([integer as u8, high as u8, low as u8])
}
