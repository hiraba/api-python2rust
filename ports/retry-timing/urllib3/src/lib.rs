//! Deterministic Retry backoff (no random jitter).
//!
//! ```rust
//! use urllib3_backoff::{get_backoff_time, Input};
//! let input: Input = serde_json::from_str(r###"{"backoff_factor":0.5,"redirects":[true,false,false,false]}"###)?;
//! let result = get_backoff_time(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub redirects: Vec<bool>,
    pub backoff_factor: f64,
    pub backoff_max: Option<f64>,
}
pub fn get_backoff_time(i: &Input) -> Result<f64, &'static str> {
    let cap = i.backoff_max.unwrap_or(120.0);
    if !cap.is_finite() || !i.backoff_factor.is_finite() || cap < 0.0 || i.backoff_factor < 0.0 {
        return Err("Backoff parameters must be finite and nonnegative");
    }
    let consecutive = i
        .redirects
        .iter()
        .rev()
        .take_while(|&&redirect| !redirect)
        .count();
    if consecutive <= 1 || i.backoff_factor == 0.0 {
        return Ok(0.0);
    }
    Ok((i.backoff_factor * 2f64.powf((consecutive - 1) as f64)).min(cap))
}
