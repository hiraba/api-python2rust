# uritemplate-expand-query

[English](#english) · [日本語](#日本語)

## English

Expand RFC 6570 query templates. The reference is `uritemplate.expand`. Supports the {?a,b} and {&a,b} operators with named scalar string variables and literal text.

From the workspace root

```sh
cargo run --locked -p uritemplate-expand-query
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"template":"/items{?q,page}","values":{"q":"茶 / tea","page":"2"}}' \
  http://127.0.0.1:8309/expand-query
```

Example response

```json
"/items?q=%E8%8C%B6%20%2F%20tea&page=2"
```

Use `BIND_ADDR` to set the listen address or call `uritemplate_expand_query::expand_query` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port uritemplate-expand-query` to check this endpoint against Python.

[uritemplate 4.2.0](https://pypi.org/project/uritemplate/4.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

RFC 6570のクエリテンプレートを展開。Python原版の `uritemplate.expand` に対応します。文字列変数に対する {?a,b} と {&a,b}、前後のリテラル文字列に対応します。

ワークスペースのルートで起動

```sh
cargo run --locked -p uritemplate-expand-query
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"template":"/items{?q,page}","values":{"q":"茶 / tea","page":"2"}}' \
  http://127.0.0.1:8309/expand-query
```

応答例

```json
"/items?q=%E8%8C%B6%20%2F%20tea&page=2"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `uritemplate_expand_query::expand_query` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port uritemplate-expand-query` を付けると単体で検証できます。

[uritemplate 4.2.0](https://pypi.org/project/uritemplate/4.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
