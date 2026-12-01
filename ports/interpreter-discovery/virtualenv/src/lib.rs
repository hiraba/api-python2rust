//! Parse Python interpreter selectors.
//!
//! ```rust
//! use virtualenv_interpreter_spec::{interpreter_spec, Input};
//! let input: Input = serde_json::from_str(r##"{"spec":"cpython3.12.2-64"}"##)?;
//! let result = interpreter_spec(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"{"implementation":"cpython","major":3,"minor":12,"micro":2,"free_threaded":false,"architecture":64}"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub spec: String,
}

/// Handles python, cpython and pypy prefixes with dotted versions, optional t and 32/64-bit suffixes.
pub fn interpreter_spec(input: &Input) -> Result<serde_json::Value, &'static str> {
    use std::sync::LazyLock;
    static SPEC: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(r"^(python|cpython|pypy)?([0-9])(?:\.([0-9]{1,3})(?:\.([0-9]{1,3}))?)?(t)?(?:-(32|64))?$").unwrap()
    });
    let m = SPEC
        .captures(&input.spec)
        .ok_or("unsupported interpreter selector")?;
    let number = |i| m.get(i).and_then(|v| v.as_str().parse::<u32>().ok());
    Ok(
        serde_json::json!({"implementation":m.get(1).map(|v|v.as_str()).filter(|v|*v!="python"),"major":number(2),"minor":number(3),"micro":number(4),"free_threaded":m.get(5).is_some(),"architecture":number(6)}),
    )
}
