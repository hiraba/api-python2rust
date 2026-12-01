//! Extract keyword spans.
//!
//! ```rust
//! use flashtext_keyword_spans::{keyword_spans, Input};
//! let input: Input = serde_json::from_str(r##"{"keywords":{"tea":"T","green tea":"GT"},"text":"GREEN tea, teatime and tea."}"##)?;
//! let result = keyword_spans(&input)?;
//! let expected: serde_json::Value = serde_json::from_str(r##"[["GT",0,9],["T",23,26]]"##)?;
//! assert_eq!(serde_json::to_value(result)?, expected);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;

#[derive(Default)]
struct Node<'a> {
    next: std::collections::BTreeMap<u8, usize>,
    label: Option<&'a str>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub keywords: std::collections::BTreeMap<String, String>,
    pub text: String,
}

/// Performs ASCII case-insensitive, whole-word, longest-match extraction for phrases made of letters, digits, underscores and spaces. End offsets are exclusive.
pub fn keyword_spans(input: &Input) -> Result<Vec<(String, usize, usize)>, &'static str> {
    if !input.text.is_ascii() {
        return Err("expected ASCII text");
    }
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let mut trie = vec![Node::default()];
    for (k, v) in &input.keywords {
        if k.is_empty()
            || v.is_empty()
            || !k.bytes().all(|b| word(b) || b == b' ')
            || !word(k.as_bytes()[0])
            || !word(k.as_bytes()[k.len() - 1])
        {
            return Err("invalid keyword");
        }
        let mut n = 0;
        for b in k.bytes().map(|c| c.to_ascii_lowercase()) {
            n = if let Some(&child) = trie[n].next.get(&b) {
                child
            } else {
                let j = trie.len();
                trie.push(Node::default());
                trie[n].next.insert(b, j);
                j
            };
        }
        if trie[n].label.replace(v).is_some() {
            return Err("duplicate keyword ignoring case");
        }
    }
    let lower = input.text.to_ascii_lowercase();
    let b = lower.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if i > 0 && word(b[i - 1]) {
            i += 1;
            continue;
        }
        let mut n = 0;
        let mut hit = None;
        for (j, &c) in b.iter().enumerate().skip(i) {
            let Some(&next) = trie[n].next.get(&c) else {
                break;
            };
            n = next;
            if (j + 1 == b.len() || !word(b[j + 1]))
                && let Some(v) = trie[n].label
            {
                hit = Some((v, j + 1));
            }
        }
        if let Some((v, end)) = hit {
            out.push((v.to_owned(), i, end));
            i = end;
        } else {
            i += 1;
        }
    }
    Ok(out)
}
