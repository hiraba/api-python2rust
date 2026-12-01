//! Encode number sequences with Sqids.
//!
//! ```rust
//! use sqids_sequence_id::{sequence_id, Input};
//! let input: Input = serde_json::from_str(r##"{"numbers":[1,2,3]}"##)?;
//! let result = sequence_id(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""86Rf07""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn shuffle(a: &mut [u8]) {
    for i in 0..a.len() - 1 {
        let j = a.len() - 1 - i;
        let r = (i * j + usize::from(a[i]) + usize::from(a[j])) % a.len();
        a.swap(i, r);
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub numbers: Vec<u64>,
}

/// Uses the default alphabet, no blocklist and no minimum padding. Inputs must fit signed 64-bit nonnegative integers.
pub fn sequence_id(input: &Input) -> Result<String, &'static str> {
    if input.numbers.is_empty() {
        return Ok(String::new());
    }
    if input.numbers.iter().any(|&v| v > i64::MAX as u64) {
        return Err("number exceeds signed 64-bit limit");
    }
    let mut a = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789".to_vec();
    shuffle(&mut a);
    let len = a.len();
    let offset = input
        .numbers
        .iter()
        .enumerate()
        .fold(input.numbers.len() % len, |sum, (i, n)| {
            (sum + usize::from(a[(n % len as u64) as usize]) + i) % len
        });
    a.rotate_left(offset);
    let mut out = vec![a[0]];
    a.reverse();
    for (i, &n) in input.numbers.iter().enumerate() {
        let mut v = n;
        let mut encoded = Vec::new();
        let base = (len - 1) as u64;
        loop {
            encoded.push(a[1 + (v % base) as usize]);
            v /= base;
            if v == 0 {
                break;
            }
        }
        out.extend(encoded.into_iter().rev());
        if i + 1 < input.numbers.len() {
            out.push(a[0]);
            shuffle(&mut a);
        }
    }
    Ok(String::from_utf8(out).unwrap())
}
