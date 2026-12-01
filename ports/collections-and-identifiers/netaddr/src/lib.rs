//! Merge IPv4 networks.
//!
//! ```rust
//! use netaddr_merge_cidrs::{merge_cidrs, Input};
//! let input: Input = serde_json::from_str(r##"{"networks":["10.0.0.1/25","10.0.0.128/25","10.0.0.2/32"]}"##)?;
//! let result = merge_cidrs(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["10.0.0.0/24"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub networks: Vec<String>,
}

/// Returns the minimal sorted set of CIDRs covering the supplied IPv4 networks. Host bits are masked.
pub fn merge_cidrs(input: &Input) -> Result<Vec<String>, &'static str> {
    use std::net::Ipv4Addr;
    let mut ranges = Vec::new();
    for s in &input.networks {
        let (addr, bits) = s.split_once('/').ok_or("expected IPv4/prefix")?;
        let addr: u32 = u32::from(addr.parse::<Ipv4Addr>().map_err(|_| "invalid IPv4")?);
        let n = bits.parse::<u32>().map_err(|_| "invalid prefix")?;
        if n > 32 {
            return Err("invalid prefix");
        }
        let size = 1u64 << (32 - n);
        let start = u64::from(addr) / size * size;
        ranges.push((start, start + size));
    }
    ranges.sort_unstable();
    let mut merged: Vec<(u64, u64)> = Vec::new();
    for (l, r) in ranges {
        if let Some(last) = merged.last_mut()
            && last.1 >= l
        {
            last.1 = last.1.max(r);
        } else {
            merged.push((l, r));
        }
    }
    let mut out = Vec::new();
    for (mut l, r) in merged {
        while l < r {
            let power = l.trailing_zeros().min((r - l).ilog2());
            out.push(format!("{}/{}", Ipv4Addr::from(l as u32), 32 - power));
            l += 1u64 << power;
        }
    }
    Ok(out)
}
