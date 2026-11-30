use axum::{Json, Router, extract::Query, http::StatusCode, routing::get};
use base64::{
    Engine, alphabet,
    engine::{GeneralPurpose, GeneralPurposeConfig, general_purpose::STANDARD},
};
use md5::Md5;
use serde_json::{Value, json};
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha512};
use std::collections::HashMap;
use unicode_normalization::UnicodeNormalization;

type Params = HashMap<String, String>;
type ApiResult = Result<Json<Value>, (StatusCode, Json<Value>)>;

fn invalid(message: &str) -> (StatusCode, Json<Value>) {
    (StatusCode::BAD_REQUEST, Json(json!({"error":message})))
}

fn text(q: &Params) -> Result<&str, (StatusCode, Json<Value>)> {
    q.get("text")
        .map(String::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| invalid("missing ?text="))
}

fn setting(q: &Params, key: &str, default: &str) -> String {
    q.get(key)
        .map(String::as_str)
        .filter(|v| !v.is_empty())
        .unwrap_or(default)
        .to_ascii_lowercase()
}

async fn slug(Query(q): Query<Params>) -> ApiResult {
    let ascii: String = text(&q)?.nfkd().filter(char::is_ascii).collect();
    let words: Vec<_> = ascii
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect();
    let mut slug = words.join("-").to_ascii_lowercase();
    slug.truncate(80);
    Ok(Json(
        json!({"slug": if slug.is_empty() { "slug" } else { &slug }}),
    ))
}

async fn hash(Query(q): Query<Params>) -> ApiResult {
    let algo = setting(&q, "algo", "sha256").replace('-', "");
    let hex = match algo.as_str() {
        "md5" => format!("{:x}", Md5::digest(text(&q)?)),
        "sha1" => format!("{:x}", Sha1::digest(text(&q)?)),
        "sha256" => format!("{:x}", Sha256::digest(text(&q)?)),
        "sha512" => format!("{:x}", Sha512::digest(text(&q)?)),
        _ => return Err(invalid("algo must be md5, sha1, sha256 or sha512")),
    };
    Ok(Json(json!({"algo":algo,"hex":hex})))
}

async fn b64(Query(q): Query<Params>) -> ApiResult {
    let value = text(&q)?;
    let output = match setting(&q, "op", "encode").as_str() {
        "encode" => STANDARD.encode(value),
        "decode" => {
            // Python 3.11 accepts nonzero unused bits and surplus padding after a full block.
            let decoder = GeneralPurpose::new(
                &alphabet::STANDARD,
                GeneralPurposeConfig::new().with_decode_allow_trailing_bits(true),
            );
            let unpadded = value.trim_end_matches('=');
            let encoded = if !unpadded.is_empty() && unpadded.len().is_multiple_of(4) {
                unpadded
            } else {
                value
            };
            decoder
                .decode(encoded)
                .ok()
                .and_then(|bytes| String::from_utf8(bytes).ok())
                .ok_or_else(|| invalid("not valid base64"))?
        }
        _ => return Err(invalid("op must be encode or decode")),
    };
    Ok(Json(json!({"result":output})))
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = Router::new()
        .route("/slug", get(slug))
        .route("/hash", get(hash))
        .route("/b64", get(b64));
    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8004".into());
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("http://{}", listener.local_addr()?);
    axum::serve(listener, app).await
}
