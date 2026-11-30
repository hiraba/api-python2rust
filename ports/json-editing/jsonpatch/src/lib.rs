//! Apply a bounded sequence of JSON Patch operations to a private copy.
//!
//! ```rust
//! use jsonpatch_apply::{apply_patch, Input};
//! let input: Input = serde_json::from_str(r###"{"document":{"tags":["a"]},"patch":[{"op":"add","path":"/tags/-","value":"b"}]}"###)?;
//! let result = apply_patch(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use json_patch::PatchOperation;
use serde::Deserialize;
use serde_json::Value;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub document: Value,
    pub patch: Vec<PatchOperation>,
}
pub fn apply_patch(i: &Input) -> Result<Value, &'static str> {
    if i.patch.len() > 128 {
        return Err("At most 128 operations are supported");
    }
    let mut result = i.document.clone();
    for op in &i.patch {
        json_patch::patch_unsafe(&mut result, std::slice::from_ref(op))
            .map_err(|_| "Patch operation failed")?;
        if serde_json::to_vec(&result)
            .map_err(|_| "Invalid JSON")?
            .len()
            > 1024 * 1024
        {
            return Err("Intermediate document exceeds 1 MiB");
        }
    }
    Ok(result)
}
