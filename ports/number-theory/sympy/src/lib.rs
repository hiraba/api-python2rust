//! Sorted positive divisors for signed 32-bit integers.
//!
//! ```rust
//! use sympy_divisors::{divisors, Input};
//! assert_eq!(divisors(&Input { n: -16, proper: true }), [1, 2, 4, 8]);
//! ```
use serde::Deserialize;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub n: i32,
    #[serde(default)]
    pub proper: bool,
}
pub fn divisors(input: &Input) -> Vec<u32> {
    let n = input.n.unsigned_abs();
    let mut small = Vec::new();
    let mut large = Vec::new();
    let mut i = 1;
    while i <= n / i {
        if n.is_multiple_of(i) {
            let other = n / i;
            small.push(i);
            if other != i {
                large.push(other)
            }
        }
        i += 1;
    }
    small.extend(large.into_iter().rev());
    if input.proper {
        small.pop();
    }
    small
}
