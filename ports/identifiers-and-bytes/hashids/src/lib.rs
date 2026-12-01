//! Encode an integer sequence with Hashids.
//!
//! ```rust
//! use hashids_encode_integers::{encode_integers, Input};
//! let input: Input = serde_json::from_str(r##"{"numbers":[1,2,3]}"##)?;
//! let result = encode_integers(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""o2fXhV""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn digits(mut n: u64, alphabet: &[u8]) -> Vec<u8> {
    let base = alphabet.len() as u64;
    let mut out = Vec::new();
    loop {
        out.push(alphabet[(n % base) as usize]);
        n /= base;
        if n == 0 {
            break;
        }
    }
    out.reverse();
    out
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub numbers: Vec<u64>,
}

/// Uses the default alphabet, empty salt and no minimum length for unsigned 64-bit numbers.
pub fn encode_integers(input: &Input) -> Result<String, &'static str> {
    if input.numbers.is_empty() {
        return Ok(String::new());
    }
    let mut alphabet = b"gjklmnopqrvwxyzABDEGJKLMNOPQRVWXYZ1234567890".to_vec();
    let seps = b"cfhistuCFHISTU";
    let index = input.numbers.iter().enumerate().fold(0, |acc, (i, n)| {
        (acc + (n % (i as u64 + 100)) as usize) % alphabet.len()
    });
    let lottery = alphabet[index];
    let mut out = vec![lottery];
    for (i, &n) in input.numbers.iter().enumerate() {
        let salt: Vec<_> = std::iter::once(lottery)
            .chain(alphabet.iter().copied())
            .take(alphabet.len())
            .collect();
        let mut sum = 0;
        for (pos, j) in (1..alphabet.len()).rev().enumerate() {
            let v = usize::from(salt[pos]);
            sum += v;
            alphabet.swap(j, (v + pos + sum) % j);
        }
        let encoded = digits(n, &alphabet);
        if i + 1 < input.numbers.len() {
            let sep = (n % (u64::from(encoded[0]) + i as u64)) as usize % seps.len();
            out.extend(encoded);
            out.push(seps[sep]);
        } else {
            out.extend(encoded);
        }
    }
    Ok(String::from_utf8(out).unwrap())
}
