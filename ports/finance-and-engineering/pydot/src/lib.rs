//! Serialize directed graphs to DOT.
//!
//! ```rust
//! use pydot_directed_graph::{directed_graph, Input};
//! let input: Input = serde_json::from_str(r##"{"name":"Tea","edges":[["leaf","water"],["water","cup"]]}"##)?;
//! let result = directed_graph(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##""digraph Tea {\nleaf -> water;\nwater -> cup;\n}\n""##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub name: String,
    pub edges: Vec<[String; 2]>,
}

/// Emits named directed graphs with ordered edges. Graph and node names are bare ASCII identifiers excluding DOT keywords.
pub fn directed_graph(input: &Input) -> Result<String, &'static str> {
    let valid = |s: &str| {
        s.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
            && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            && !matches!(
                s.to_ascii_lowercase().as_str(),
                "node" | "edge" | "graph" | "digraph" | "strict" | "subgraph"
            )
    };
    if !valid(&input.name) {
        return Err("invalid graph name");
    }
    let mut out = format!("digraph {} {{\n", input.name);
    for [a, b] in &input.edges {
        if !valid(a) || !valid(b) {
            return Err("invalid node name");
        }
        out.push_str(&format!("{a} -> {b};\n"));
    }
    out.push_str("}\n");
    Ok(out)
}
