# markdown2-atx-render

[English](#english) · [日本語](#日本語)

## English

Render Markdown ATX headings. The reference is `markdown2.markdown`. Renders single-line headings with one to six hashes, a space, and plain text made of letters, numbers, spaces or ampersands.

From the workspace root

```sh
cargo run --locked -p markdown2-atx-render
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"source":"# Tea & Milk\n\n### 紅茶"}' \
  http://127.0.0.1:8324/atx-render
```

Example response

```json
"<h1>Tea &amp; Milk</h1>\n\n<h3>紅茶</h3>\n"
```

Use `BIND_ADDR` to set the listen address or call `markdown2_atx_render::atx_render` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port markdown2-atx-render` to check this endpoint against Python.

[markdown2 2.5.5](https://pypi.org/project/markdown2/2.5.5/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

MarkdownのATX見出しをHTML化。Python原版の `markdown2.markdown` に対応します。1〜6個のシャープと空白で始まる見出しを処理し、英数字・日本語・空白・アンパサンドを扱います。

ワークスペースのルートで起動

```sh
cargo run --locked -p markdown2-atx-render
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"source":"# Tea & Milk\n\n### 紅茶"}' \
  http://127.0.0.1:8324/atx-render
```

応答例

```json
"<h1>Tea &amp; Milk</h1>\n\n<h3>紅茶</h3>\n"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `markdown2_atx_render::atx_render` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port markdown2-atx-render` を付けると単体で検証できます。

[markdown2 2.5.5](https://pypi.org/project/markdown2/2.5.5/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
