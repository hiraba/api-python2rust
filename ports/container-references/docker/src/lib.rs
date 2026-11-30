//! Split container image references into repository and tag or digest.
//!
//! ```rust
//! use docker_image_reference::{split_reference, Input};
//! let input: Input = serde_json::from_str(r#"{"image":"localhost:5000/team/app:v2"}"#)?;
//! let result = split_reference(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["localhost:5000/team/app","v2"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub image: String,
}

/// Separates literal strings using Docker SDK rules, including a registry port and digest references. A missing tag is null.
pub fn split_reference(input: &Input) -> Result<(String, Option<String>), &'static str> {
    let split = input.image.rsplit_once('@').or_else(|| {
        input
            .image
            .rsplit_once(':')
            .filter(|(_, tag)| !tag.contains('/'))
    });
    Ok(match split {
        Some((repo, tag)) => (repo.into(), Some(tag.into())),
        None => (input.image.clone(), None),
    })
}
