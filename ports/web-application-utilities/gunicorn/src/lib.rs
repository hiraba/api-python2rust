//! Parse Gunicorn TCP bind addresses.
//!
//! ```rust
//! use gunicorn_bind_address::{bind_address, Input};
//! let input: Input = serde_json::from_str(r##"{"address":"tcp://[::1]:9200","default_port":8000}"##)?;
//! let result = bind_address(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["::1",9200]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub address: String,
    pub default_port: u16,
}

/// Supports hostnames, bracketed IPv6, optional tcp:// and a default port. An empty address selects 0.0.0.0.
pub fn bind_address(input: &Input) -> Result<(String, u16), &'static str> {
    let s = input
        .address
        .strip_prefix("tcp://")
        .unwrap_or(&input.address);
    if s.is_empty() {
        return Ok(("0.0.0.0".into(), input.default_port));
    }
    let (host, port) = if let Some(t) = s.strip_prefix('[') {
        let (h, end) = t.split_once(']').ok_or("unclosed IPv6 address")?;
        h.parse::<std::net::Ipv6Addr>()
            .map_err(|_| "invalid IPv6")?;
        (
            h,
            if end.is_empty() {
                None
            } else {
                Some(end.strip_prefix(':').ok_or("invalid suffix")?)
            },
        )
    } else {
        let (h, p) = s.split_once(':').map_or((s, None), |(h, p)| (h, Some(p)));
        if !h
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_'))
        {
            return Err("expected TCP host");
        }
        (h, p)
    };
    Ok((
        host.to_ascii_lowercase(),
        port.map(str::parse)
            .transpose()
            .map_err(|_| "invalid port")?
            .unwrap_or(input.default_port),
    ))
}
