# dominate-html-element

[English](#english) · [日本語](#日本語)

## English

Render an HTML element. The reference is `dominate.tags`. Renders a p, span, a or div with text and sorted title, id or href attributes.

From the workspace root

```sh
cargo run --locked -p dominate-html-element
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"tag":"p","attrs":[["title","A&B"]],"text":"Tea < milk"}' \
  http://127.0.0.1:8370/html-element
```

Example response

```json
"<p title=\"A&amp;B\">Tea &lt; milk</p>"
```

Use `BIND_ADDR` to set the listen address or call `dominate_html_element::html_element` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port dominate-html-element` to check this endpoint against Python.

[dominate 3.1.0](https://pypi.org/project/dominate/3.1.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

HTML要素を生成。Python原版の `dominate.tags` に対応します。p・span・a・divの本文とtitle・id・href属性をエスケープし、属性名順に出力します。

ワークスペースのルートで起動

```sh
cargo run --locked -p dominate-html-element
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"tag":"p","attrs":[["title","A&B"]],"text":"Tea < milk"}' \
  http://127.0.0.1:8370/html-element
```

応答例

```json
"<p title=\"A&amp;B\">Tea &lt; milk</p>"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `dominate_html_element::html_element` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port dominate-html-element` を付けると単体で検証できます。

[dominate 3.1.0](https://pypi.org/project/dominate/3.1.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
