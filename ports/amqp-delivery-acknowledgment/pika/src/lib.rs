//! Encode AMQP delivery acknowledgments.
//!
//! ```rust
//! use pika_basic_ack::{ack_payload, Input};
//! let input: Input = serde_json::from_str(r##"{"delivery_tag":258,"multiple":true}"##)?;
//! let result = ack_payload(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[0,0,0,0,0,0,1,2,1]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub delivery_tag: u64,
    pub multiple: bool,
}

/// Encodes the Basic.Ack method arguments as an unsigned 64-bit delivery tag and the multiple flag. Returns the nine payload bytes.
pub fn ack_payload(input: &Input) -> Result<Vec<u8>, &'static str> {
    let mut bytes = input.delivery_tag.to_be_bytes().to_vec();
    bytes.push(u8::from(input.multiple));
    Ok(bytes)
}
