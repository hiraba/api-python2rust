# rfc3986-normalize-escapes

[English](#english) · [日本語](#日本語)

## English

Normalize URI percent escapes. The reference is `rfc3986.normalizers.normalize_percent_characters`. Uppercases hexadecimal digits in complete escapes and preserves all other characters.

From the workspace root

```sh
cargo run --locked -p rfc3986-normalize-escapes
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":"/%e9%9b%aa?a=%2f"}' \
  http://127.0.0.1:8308/normalize-escapes
```

Example response

```json
"/%E9%9B%AA?a=%2F"
```

Use `BIND_ADDR` to set the listen address or call `rfc3986_normalize_escapes::normalize_escapes` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port rfc3986-normalize-escapes` to check this endpoint against Python.

[rfc3986 2.0.0](https://pypi.org/project/rfc3986/2.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

URIのパーセント表記を正規化。Python原版の `rfc3986.normalizers.normalize_percent_characters` に対応します。完全なエスケープの16進数字を大文字にし、それ以外を保持します。

ワークスペースのルートで起動

```sh
cargo run --locked -p rfc3986-normalize-escapes
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":"/%e9%9b%aa?a=%2f"}' \
  http://127.0.0.1:8308/normalize-escapes
```

応答例

```json
"/%E9%9B%AA?a=%2F"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `rfc3986_normalize_escapes::normalize_escapes` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port rfc3986-normalize-escapes` を付けると単体で検証できます。

[rfc3986 2.0.0](https://pypi.org/project/rfc3986/2.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
