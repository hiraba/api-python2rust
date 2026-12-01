//! Return exact Fibonacci numbers.
//!
//! ```rust
//! use mpmath_fibonacci::{fibonacci, Input};
//! let input: Input = serde_json::from_str(r##"{"index":100}"##)?;
//! let result = fibonacci(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""354224848179261915075""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub index: u32,
}

/// Supports nonnegative indices through 10,000 and returns decimal digits as a string.
pub fn fibonacci(input: &Input) -> Result<String, &'static str> {
    if input.index > 10000 {
        return Err("index exceeds 10000");
    }
    let (mut a, mut b) = (vec![0u32], vec![1u32]);
    for _ in 0..input.index {
        a.resize(b.len(), 0);
        let mut carry = 0;
        for (x, y) in a.iter_mut().zip(&b) {
            let sum = *x + *y + carry;
            *x = sum % 1_000_000_000;
            carry = sum / 1_000_000_000;
        }
        if carry != 0 {
            a.push(carry);
        }
        std::mem::swap(&mut a, &mut b);
    }
    let mut digits = a.iter().rev();
    let mut out = digits.next().unwrap().to_string();
    use std::fmt::Write;
    for n in digits {
        write!(out, "{n:09}").unwrap();
    }
    Ok(out)
}
