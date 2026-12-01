# markdown-heading-ids

[English](#english) · [日本語](#日本語)

## English

Generate unique Markdown heading anchors. The reference is `markdown.extensions.toc.slugify and unique`. Applies ASCII slugification with a hyphen separator, then resolves collisions in heading order, including empty slugs and existing numeric suffixes.

From the workspace root

```sh
cargo run --locked -p markdown-heading-ids
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"headings":["Café au lait","Café au lait","Rust & Python"]}' \
  http://127.0.0.1:8191/heading-ids
```

Example response

```json
["cafe-au-lait","cafe-au-lait_1","rust-python"]
```

Use `BIND_ADDR` to set the listen address or call `markdown_heading_ids::heading_ids` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port markdown-heading-ids` to check this endpoint against Python.

[Markdown 3.11.4](https://pypi.org/project/Markdown/3.11.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Markdown見出しの一意なアンカーを生成。Python原版の `markdown.extensions.toc.slugify and unique` に対応します。ASCIIへの正規化とハイフン区切りを適用し、空のIDや既存の連番も考慮して見出し順に一意化します。

ワークスペースのルートで起動

```sh
cargo run --locked -p markdown-heading-ids
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"headings":["Café au lait","Café au lait","Rust & Python"]}' \
  http://127.0.0.1:8191/heading-ids
```

応答例

```json
["cafe-au-lait","cafe-au-lait_1","rust-python"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `markdown_heading_ids::heading_ids` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port markdown-heading-ids` を付けると単体で検証できます。

[Markdown 3.11.4](https://pypi.org/project/Markdown/3.11.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
