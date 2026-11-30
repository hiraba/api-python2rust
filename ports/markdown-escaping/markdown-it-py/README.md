# markdown-it-escape

[English](#english) · [日本語](#日本語)

## English

Escape text for Markdown HTML output. The reference is `markdown_it.common.utils.escapeHtml`. Escapes ampersands, angle brackets and double quotes in text. Existing entities are escaped again.

From the workspace root

```sh
cargo run --locked -p markdown-it-escape
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"a & <b title=\"x\">"}' \
  http://127.0.0.1:8065/escape-html
```

Example response

```json
"a &amp; &lt;b title=&quot;x&quot;&gt;"
```

Use `BIND_ADDR` to set the listen address or call `markdown_it_escape::escape_html` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port markdown-it-escape` to check this endpoint against Python.

[markdown-it-py 4.3.0](https://pypi.org/project/markdown-it-py/4.3.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

MarkdownのHTML出力用エスケープ。Python原版の `markdown_it.common.utils.escapeHtml` に対応します。文字列中のアンパサンド、山括弧、二重引用符をエスケープします。既存の文字参照も再度エスケープします。

ワークスペースのルートで起動

```sh
cargo run --locked -p markdown-it-escape
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"a & <b title=\"x\">"}' \
  http://127.0.0.1:8065/escape-html
```

応答例

```json
"a &amp; &lt;b title=&quot;x&quot;&gt;"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `markdown_it_escape::escape_html` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port markdown-it-escape` を付けると単体で検証できます。

[markdown-it-py 4.3.0](https://pypi.org/project/markdown-it-py/4.3.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
