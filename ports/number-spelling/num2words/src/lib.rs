//! Spell English cardinal integers.
//!
//! ```rust
//! use num2words_english::{english_cardinal, Input};
//! let input: Input = serde_json::from_str(r##"{"number":123045}"##)?;
//! let result = english_cardinal(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""one hundred and twenty-three thousand and forty-five""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn cardinal(n: usize) -> String {
    const SMALL: [&str; 20] = [
        "zero",
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "seven",
        "eight",
        "nine",
        "ten",
        "eleven",
        "twelve",
        "thirteen",
        "fourteen",
        "fifteen",
        "sixteen",
        "seventeen",
        "eighteen",
        "nineteen",
    ];
    const TENS: [&str; 10] = [
        "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
    ];
    if n < 20 {
        return SMALL[n].into();
    }
    if n < 100 {
        let tens = TENS[n / 10];
        return if n.is_multiple_of(10) {
            tens.into()
        } else {
            format!("{tens}-{}", SMALL[n % 10])
        };
    }
    let (scale, unit) = if n >= 1_000_000 {
        (1_000_000, "million")
    } else if n >= 1000 {
        (1000, "thousand")
    } else {
        (100, "hundred")
    };
    let mut words = format!("{} {unit}", cardinal(n / scale));
    let rest = n % scale;
    if rest > 0 {
        words.push_str(if rest < 100 { " and " } else { ", " });
        words.push_str(&cardinal(rest));
    }
    words
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub number: i64,
}

/// Spells integers from −999999999 to 999999999 with British English conjunctions, hyphens and punctuation.
pub fn english_cardinal(input: &Input) -> Result<String, &'static str> {
    let n = input.number.unsigned_abs();
    if n > 999_999_999 {
        return Err("number exceeds supported range");
    }
    let words = cardinal(n as usize);
    Ok(if input.number < 0 {
        format!("minus {words}")
    } else {
        words
    })
}
