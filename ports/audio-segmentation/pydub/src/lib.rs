//! Detect silent intervals in PCM audio.
//!
//! ```rust
//! use pydub_silence::{detect, Input};
//! let input: Input = serde_json::from_str(r#"{"samples":[0,0,0,16000,16000,0,0],"rate":1000,"window":2,"step":1,"dbfs":-40}"#)?;
//! let result = detect(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[[0,3],[5,7]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub samples: Vec<i16>,
    pub rate: u32,
    pub window: usize,
    pub step: usize,
    pub dbfs: f64,
}

/// Accepts signed 16-bit mono PCM at an integer number of samples per millisecond, with a whole-millisecond duration. Window and step are positive milliseconds; threshold is in dBFS.
pub fn detect(input: &Input) -> Result<Vec<[usize; 2]>, &'static str> {
    if input.rate == 0 || !input.rate.is_multiple_of(1000) || input.window == 0 || input.step == 0 {
        return Err("Invalid sample rate, window or step");
    }
    let per_ms = (input.rate / 1000) as usize;
    if !input.samples.len().is_multiple_of(per_ms) {
        return Err("Expected a whole number of milliseconds");
    }
    let duration = input.samples.len() / per_ms;
    if duration < input.window {
        return Ok(Vec::new());
    }
    let mut energy = vec![0_u64];
    for frame in input.samples.chunks_exact(per_ms) {
        let power: u64 = frame.iter().map(|&s| i64::from(s).pow(2) as u64).sum();
        energy.push(
            energy
                .last()
                .copied()
                .unwrap()
                .checked_add(power)
                .ok_or("Audio exceeds energy range")?,
        );
    }
    let threshold = 32768.0 * 10_f64.powf(input.dbfs / 20.0);
    let last = duration - input.window;
    let starts = (0..=last)
        .step_by(input.step)
        .chain((!last.is_multiple_of(input.step)).then_some(last));
    let mut result: Vec<[usize; 2]> = Vec::new();
    let mut previous = None;
    for start in starts {
        let sum = energy[start + input.window] - energy[start];
        let rms = (sum as f64 / (input.window * per_ms) as f64).sqrt().floor();
        if rms > threshold {
            continue;
        }
        let end = start + input.window;
        if let Some(span) = result.last_mut()
            && (start <= span[1] || previous == start.checked_sub(input.step))
        {
            span[1] = end;
        } else {
            result.push([start, end]);
        }
        previous = Some(start);
    }
    Ok(result)
}
