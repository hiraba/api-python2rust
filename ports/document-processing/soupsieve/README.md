# soupsieve-escape-identifier

[English](#english) · [日本語](#日本語)

## English

Escape CSS identifiers. The reference is `soupsieve.escape`. Implements CSSOM identifier escaping for control characters, initial digits, punctuation and Unicode.

From the workspace root

```sh
cargo run --locked -p soupsieve-escape-identifier
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":"2 red#雪"}' \
  http://127.0.0.1:8329/escape-identifier
```

Example response

```json
"\\32 \\ red\\#雪"
```

Use `BIND_ADDR` to set the listen address or call `soupsieve_escape_identifier::escape_identifier` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port soupsieve-escape-identifier` to check this endpoint against Python.

[soupsieve 4.1.3](https://pypi.org/project/soupsieve/4.1.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

CSS識別子をエスケープ。Python原版の `soupsieve.escape` に対応します。制御文字、先頭の数字、句読点、UnicodeをCSSOMの規則で処理します。

ワークスペースのルートで起動

```sh
cargo run --locked -p soupsieve-escape-identifier
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":"2 red#雪"}' \
  http://127.0.0.1:8329/escape-identifier
```

応答例

```json
"\\32 \\ red\\#雪"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `soupsieve_escape_identifier::escape_identifier` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port soupsieve-escape-identifier` を付けると単体で検証できます。

[soupsieve 4.1.3](https://pypi.org/project/soupsieve/4.1.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
