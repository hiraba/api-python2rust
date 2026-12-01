//! Locate top-level Python definitions.
//!
//! ```rust
//! use jedi_module_names::{module_names, Input};
//! let input: Input = serde_json::from_str(r##"{"source":"x = 2\nclass Tea: pass\ndef brew(): pass"}"##)?;
//! let result = module_names(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[["x","statement",1,0],["Tea","class",2,6],["brew","function",3,4]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub source: String,
}

/// (Name, kind, one-based line, zero-based column).
pub type Definition = (String, String, usize, usize);

/// Scans one-line pass-only functions and classes and integer assignments with ASCII identifiers. Returns name, kind, line and column.
pub fn module_names(input: &Input) -> Result<Vec<Definition>, &'static str> {
    static DECLARATION: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(concat!(
            r"^(?:def ([A-Za-z_]\w*)\(\): pass|",
            r"class ([A-Za-z_]\w*): pass|([A-Za-z_]\w*)\s*=\s*-?[0-9]+)$"
        ))
        .unwrap()
    });
    let mut out = Vec::new();
    for (i, line) in input.source.lines().enumerate() {
        let line = line.trim_end();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if !line.is_ascii() {
            return Err("expected an ASCII declaration");
        }
        let cap = DECLARATION
            .captures(line)
            .ok_or("unsupported declaration")?;
        for (j, kind) in [(1, "function"), (2, "class"), (3, "statement")] {
            if let Some(m) = cap.get(j) {
                if matches!(
                    m.as_str(),
                    "False"
                        | "None"
                        | "True"
                        | "and"
                        | "as"
                        | "assert"
                        | "async"
                        | "await"
                        | "break"
                        | "class"
                        | "continue"
                        | "def"
                        | "del"
                        | "elif"
                        | "else"
                        | "except"
                        | "finally"
                        | "for"
                        | "from"
                        | "global"
                        | "if"
                        | "import"
                        | "in"
                        | "is"
                        | "lambda"
                        | "nonlocal"
                        | "not"
                        | "or"
                        | "pass"
                        | "raise"
                        | "return"
                        | "try"
                        | "while"
                        | "with"
                        | "yield"
                ) {
                    return Err("reserved Python keyword");
                }
                out.push((m.as_str().into(), kind.into(), i + 1, m.start()));
            }
        }
    }
    Ok(out)
}
