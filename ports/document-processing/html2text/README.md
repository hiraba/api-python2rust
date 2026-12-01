# html2text-paragraph-markdown

[English](#english) · [日本語](#日本語)

## English

Convert simple HTML paragraphs to Markdown. The reference is `html2text.HTML2Text.handle`. Accepts p, em, strong and br elements with plain inline text and XML-compatible entities. Wrapping is disabled.

From the workspace root

```sh
cargo run --locked -p html2text-paragraph-markdown
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"html":"<p>Tea <strong>now</strong>.</p><p>More <em>tea</em>.</p>"}' \
  http://127.0.0.1:8325/paragraph-markdown
```

Example response

```json
"Tea **now**.\n\nMore _tea_.\n"
```

Use `BIND_ADDR` to set the listen address or call `html2text_paragraph_markdown::paragraph_markdown` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port html2text-paragraph-markdown` to check this endpoint against Python.

[html2text 2025.4.15](https://pypi.org/project/html2text/2025.4.15/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

HTML段落をMarkdownに変換。Python原版の `html2text.HTML2Text.handle` に対応します。p・em・strong・br要素とXML互換の文字参照を扱い、自動折り返しは行いません。

ワークスペースのルートで起動

```sh
cargo run --locked -p html2text-paragraph-markdown
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"html":"<p>Tea <strong>now</strong>.</p><p>More <em>tea</em>.</p>"}' \
  http://127.0.0.1:8325/paragraph-markdown
```

応答例

```json
"Tea **now**.\n\nMore _tea_.\n"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `html2text_paragraph_markdown::paragraph_markdown` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port html2text-paragraph-markdown` を付けると単体で検証できます。

[html2text 2025.4.15](https://pypi.org/project/html2text/2025.4.15/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
