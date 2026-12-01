//! Build an OpenAPI operation document.
//!
//! ```rust
//! use apispec_operation_document::{operation_document, Input};
//! let input: Input = serde_json::from_str(r##"{"title":"Tea API","version":"1","operations":[["/teas","get","List teas","OK"]]}"##)?;
//! let result = operation_document(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"{"paths":{"/teas":{"get":{"summary":"List teas","responses":{"200":{"description":"OK"}}}}},"info":{"title":"Tea API","version":"1"},"openapi":"3.0.3"}"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub title: String,
    pub version: String,
    pub operations: Vec<[String; 4]>,
}

/// Builds OpenAPI 3.0.3 paths with GET, POST, PUT, PATCH or DELETE operations and a described 200 response.
pub fn operation_document(input: &Input) -> Result<serde_json::Value, &'static str> {
    let mut paths = std::collections::BTreeMap::<
        &str,
        std::collections::BTreeMap<&str, serde_json::Value>,
    >::new();
    for [path, method, summary, response] in &input.operations {
        if !path.starts_with('/')
            || !matches!(method.as_str(), "get" | "post" | "put" | "patch" | "delete")
        {
            return Err("invalid path or method");
        }
        paths.entry(path).or_default().insert(
            method,
            serde_json::json!({"summary":summary,"responses":{"200":{"description":response}}}),
        );
    }
    Ok(
        serde_json::json!({"openapi":"3.0.3","info":{"title":input.title,"version":input.version},"paths":paths}),
    )
}
