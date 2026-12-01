//! Place Mandarin tone diacritics.
//!
//! ```rust
//! use pypinyin_tone_marks::{tone_marks, Input};
//! let input: Input = serde_json::from_str(r##"{"syllables":["ni3","hao3","liu2","shui3","nv3"]}"##)?;
//! let result = tone_marks(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["nǐ","hǎo","liú","shuǐ","nǚ"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub syllables: Vec<String>,
}

/// Converts lowercase single-vowel-bearing syllables in numbered spelling, including iu, ui, ou and v for ü. Neutral tone uses 5 or no number.
pub fn tone_marks(input: &Input) -> Result<Vec<String>, &'static str> {
    input
        .syllables
        .iter()
        .map(|syllable| {
            let tone = syllable.chars().last().and_then(|c| c.to_digit(10));
            if tone.is_some_and(|t| !(1..=5).contains(&t)) {
                return Err("invalid tone");
            }
            let s = if tone.is_some() {
                &syllable[..syllable.len() - 1]
            } else {
                syllable
            };
            if s.is_empty() || !s.chars().all(|c| c.is_ascii_lowercase() || c == 'ü') {
                return Err("invalid syllable");
            }
            let s = s.replace('v', "ü");
            let mut chars: Vec<_> = s.chars().collect();
            let i = chars
                .iter()
                .position(|&c| c == 'a')
                .or_else(|| chars.iter().position(|&c| c == 'e'))
                .or_else(|| s.find("ou").map(|i| s[..i].chars().count()))
                .or_else(|| chars.iter().rposition(|c| "iouü".contains(*c)))
                .ok_or("expected vowel")?;
            if let Some(t @ 1..=4) = tone {
                let marks = match chars[i] {
                    'a' => "āáǎà",
                    'e' => "ēéěè",
                    'i' => "īíǐì",
                    'o' => "ōóǒò",
                    'u' => "ūúǔù",
                    _ => "ǖǘǚǜ",
                };
                chars[i] = marks.chars().nth((t - 1) as usize).unwrap();
            }
            Ok(chars.into_iter().collect())
        })
        .collect()
}
