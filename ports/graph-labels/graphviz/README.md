# graphviz-dot-id

[English](#english) · [日本語](#日本語)

## English

Quote Graphviz DOT identifiers. The reference is `graphviz.quoting.quote`. Supports plain single-line identifiers, numeric literals, keywords, quoted text and HTML-like labels.

From the workspace root

```sh
cargo run --locked -p graphviz-dot-id
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"identifier":"New York"}' \
  http://127.0.0.1:8151/quote-id
```

Example response

```json
"\"New York\""
```

Use `BIND_ADDR` to set the listen address or call `graphviz_dot_id::quote_id` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port graphviz-dot-id` to check this endpoint against Python.

[graphviz 0.21](https://pypi.org/project/graphviz/0.21/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

GraphvizのDOT識別子を引用処理する。Python原版の `graphviz.quoting.quote` に対応します。1行の識別子・数値・予約語・引用符を含む文字列・HTML形式のラベルに対応します。

ワークスペースのルートで起動

```sh
cargo run --locked -p graphviz-dot-id
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"identifier":"New York"}' \
  http://127.0.0.1:8151/quote-id
```

応答例

```json
"\"New York\""
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `graphviz_dot_id::quote_id` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port graphviz-dot-id` を付けると単体で検証できます。

[graphviz 0.21](https://pypi.org/project/graphviz/0.21/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
