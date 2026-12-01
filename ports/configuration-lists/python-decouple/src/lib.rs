//! Parse delimited configuration lists.
//!
//! ```rust
//! use decouple_csv::{parse_list, Input};
//! let input: Input = serde_json::from_str(r##"{"value":"one,\"two,three\", four","delimiter":","}"##)?;
//! let result = parse_list(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"["one","two,three","four"]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

fn trim_token(value: &str) -> String {
    value
        .trim_matches([' ', '\t', '\n', '\r', '\u{b}', '\u{c}'])
        .to_owned()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub value: Option<String>,
    pub delimiter: char,
}

/// Parses a single line with comma, semicolon or pipe delimiters, shell-style quoting and escaping, and unquoted # comments. A null input gives an empty list.
pub fn parse_list(input: &Input) -> Result<Vec<String>, &'static str> {
    if !matches!(input.delimiter, ',' | ';' | '|') {
        return Err("expected comma, semicolon or pipe");
    }
    let Some(line) = &input.value else {
        return Ok(Vec::new());
    };
    if line.contains(['\r', '\n']) {
        return Err("expected one input line");
    }
    let mut result = Vec::new();
    let mut token = String::new();
    let mut quote = None;
    let mut active = false;
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if let Some(q) = quote {
            if c == q {
                quote = None;
            } else if c == '\\' && q == '"' {
                let escaped = chars.next().ok_or("trailing escape")?;
                if escaped != q && escaped != '\\' {
                    token.push('\\');
                }
                token.push(escaped);
            } else {
                token.push(c);
            }
            continue;
        }
        if c == input.delimiter {
            if active {
                result.push(trim_token(&token));
                token.clear();
                active = false;
            }
        } else if c == '#' {
            break;
        } else {
            active = true;
            match c {
                '\'' | '"' => quote = Some(c),
                '\\' => token.push(chars.next().ok_or("trailing escape")?),
                _ => token.push(c),
            }
        }
    }
    if quote.is_some() {
        return Err("unterminated quote");
    }
    if active {
        result.push(trim_token(&token));
    }
    Ok(result)
}
