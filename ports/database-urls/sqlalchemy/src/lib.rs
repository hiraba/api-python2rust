//! Render URL components locally, following SQLAlchemy's component-specific quoting.
//!
//! ```rust
//! use sqlalchemy_url::{render_as_string, Input};
//! let input: Input = serde_json::from_str(r###"{"drivername":"postgresql","username":"demo","host":"::1","port":5432,"database":"my db"}"###)?;
//! let result = render_as_string(&input)?;
//! println!("{}", serde_json::to_string(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use serde::Deserialize;
use std::{collections::BTreeMap, fmt::Write};
#[derive(Deserialize)]
#[serde(untagged)]
pub enum QueryValue {
    One(String),
    Many(Vec<String>),
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub drivername: String,
    pub username: Option<String>,
    pub password: Option<String>,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub database: Option<String>,
    pub hide_password: Option<bool>,
    #[serde(default)]
    pub query: BTreeMap<String, QueryValue>,
}
fn quote(s: &str, keep: &str, plus: bool) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) || keep.as_bytes().contains(&b) {
            out.push(char::from(b))
        } else if b == b' ' && plus {
            out.push('+')
        } else {
            write!(out, "%{b:02X}").unwrap()
        }
    }
    out
}
pub fn render_as_string(i: &Input) -> Result<String, &'static str> {
    let mut url = format!("{}://", i.drivername);
    if let Some(user) = &i.username {
        url.push_str(&quote(user, " +", false));
        if let Some(p) = &i.password {
            url.push(':');
            if i.hide_password.unwrap_or(true) {
                url.push_str("***")
            } else {
                url.push_str(&quote(p, " +", false))
            }
        }
        url.push('@')
    }
    if let Some(h) = &i.host {
        if h.contains(':') {
            write!(url, "[{h}]").unwrap()
        } else {
            url.push_str(h)
        }
    }
    if let Some(port) = i.port {
        write!(url, ":{port}").unwrap()
    }
    if let Some(db) = &i.database {
        url.push('/');
        url.push_str(&quote(db, " +/", false))
    }
    if !i.query.is_empty() {
        url.push('?');
        let mut first = true;
        for (key, val) in &i.query {
            let vals = match val {
                QueryValue::One(v) => std::slice::from_ref(v),
                QueryValue::Many(v) => v.as_slice(),
            };
            for v in vals {
                if !first {
                    url.push('&')
                }
                first = false;
                url.push_str(&quote(key, "", true));
                url.push('=');
                url.push_str(&quote(v, "", true));
                if url.len() > 4 * 1024 * 1024 {
                    return Err("Encoded URL exceeds 4 MiB");
                }
            }
        }
    }
    Ok(url)
}
