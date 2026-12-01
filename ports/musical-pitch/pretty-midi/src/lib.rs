//! Convert MIDI pitches to names and frequencies.
//!
//! ```rust
//! use pretty_midi_pitch::{pitch, Input};
//! let input: Input = serde_json::from_str(r##"{"note":69}"##)?;
//! let result = pitch(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["A4",440.0]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub note: u8,
}

/// Maps integer MIDI notes from 0 to 127 to sharp-based names and equal-tempered frequencies in hertz at A4 = 440 Hz.
pub fn pitch(input: &Input) -> Result<(String, f64), &'static str> {
    if input.note > 127 {
        return Err("MIDI notes range from 0 to 127");
    }
    let names = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    let name = format!(
        "{}{}",
        names[usize::from(input.note % 12)],
        i16::from(input.note / 12) - 1
    );
    let frequency = 440.0 * 2.0_f64.powf((f64::from(input.note) - 69.0) / 12.0);
    Ok((name, frequency))
}
