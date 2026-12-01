# frontmatter-json

[English](#english) · [日本語](#日本語)

## English

Read JSON front matter and document text. The reference is `frontmatter.parse with JSONHandler`. Accepts an opening and closing brace each on its own line. Plain text has empty metadata. Strips surrounding document whitespace.

From the workspace root

```sh
cargo run --locked -p frontmatter-json
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"{\n\"title\":\"Rust\"\n}\n\nHello"}' \
  http://127.0.0.1:8152/parse-document
```

Example response

```json
[{"title":"Rust"},"Hello"]
```

Use `BIND_ADDR` to set the listen address or call `frontmatter_json::parse_document` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port frontmatter-json` to check this endpoint against Python.

[python-frontmatter 1.3.0](https://pypi.org/project/python-frontmatter/1.3.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

JSONフロントマターと本文を読み取る。Python原版の `frontmatter.parse with JSONHandler` に対応します。独立した行の波括弧で囲まれたJSONオブジェクトを読み取り、本文の前後の空白を除去します。通常のテキストのメタデータは空です。

ワークスペースのルートで起動

```sh
cargo run --locked -p frontmatter-json
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"{\n\"title\":\"Rust\"\n}\n\nHello"}' \
  http://127.0.0.1:8152/parse-document
```

応答例

```json
[{"title":"Rust"},"Hello"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `frontmatter_json::parse_document` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port frontmatter-json` を付けると単体で検証できます。

[python-frontmatter 1.3.0](https://pypi.org/project/python-frontmatter/1.3.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
