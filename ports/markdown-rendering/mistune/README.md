# mistune-blocks

[English](#english) · [日本語](#日本語)

## English

Render Markdown headings, paragraphs, emphasis and code. `mistune.create_markdown` is the Python reference. The supported CommonMark forms are paragraphs, headings, inline emphasis, inline code and code blocks. The comparison checks decoded text, element structure and attributes. Input is limited to 64 KiB. Links, lists, raw HTML and plugin extensions are outside the subset.

From the workspace root

```sh
cargo run --locked -p mistune-blocks
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"# Notes\n\nA **bold** word."}' \
  http://127.0.0.1:8050/render
```

Example response

```json
"<h1>Notes</h1>\n<p>A <strong>bold</strong> word.</p>\n"
```

Use `BIND_ADDR` to change the listener or call `mistune_blocks::render` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port mistune-blocks`.

[mistune 3.4.0](https://pypi.org/project/mistune/3.4.0/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

Markdownの見出し・段落・強調・コードをHTML化。`mistune.create_markdown` を移植しました。段落、見出し、強調、インラインコード、コードブロックに対応します。比較対象は復号したテキスト、HTML要素構造、属性です。入力は64 KiBまでで、リンク・リスト・生HTML・プラグイン拡張は対象外です。

ワークスペースのルートから起動

```sh
cargo run --locked -p mistune-blocks
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"# Notes\n\nA **bold** word."}' \
  http://127.0.0.1:8050/render
```

応答例

```json
"<h1>Notes</h1>\n<p>A <strong>bold</strong> word.</p>\n"
```

待受先は `BIND_ADDR` で変更できます。Rustからは `mistune_blocks::render` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port mistune-blocks` で選択できます。

[mistune 3.4.0](https://pypi.org/project/mistune/3.4.0/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)
