//! Convert MIDI delta ticks into elapsed seconds.
//!
//! ```rust
//! use mido_tick_timing::{event_times, Input};
//! let input: Input = serde_json::from_str(r#"{"deltas":[0,240,240,480],"ticks_per_beat":480,"tempo":500000}"#)?;
//! let result = event_times(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[0.0,0.25,0.5,1.0]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub deltas: Vec<u32>,
    pub ticks_per_beat: u32,
    pub tempo: u32,
}

/// Returns cumulative event times for a fixed PPQN and tempo in microseconds per quarter note. All tick deltas are nonnegative.
pub fn event_times(input: &Input) -> Result<Vec<f64>, &'static str> {
    if input.ticks_per_beat == 0 || input.tempo == 0 {
        return Err("Expected positive resolution and tempo");
    }
    let scale = (f64::from(input.tempo) * 1e-6) / f64::from(input.ticks_per_beat);
    let mut elapsed = 0.;
    Ok(input
        .deltas
        .iter()
        .map(|&tick| {
            elapsed += f64::from(tick) * scale;
            elapsed
        })
        .collect())
}
