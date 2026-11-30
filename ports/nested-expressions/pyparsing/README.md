# pyparsing-nested

[English](#english) · [日本語](#日本語)

## English

Parse balanced parenthesized lists of words. The reference is `pyparsing.nested_expr`. Uses nested_expr with an explicit ASCII word grammar (letters, digits, _, - and .) and no ignored expressions. Requires one balanced top-level group; maximum depth is 64.

From the workspace root

```sh
cargo run --locked -p pyparsing-nested
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"expression":"(root (left x-y) (right))"}' \
  http://127.0.0.1:8140/parse-nested
```

Example response

```json
["root",["left","x-y"],["right"]]
```

Use `BIND_ADDR` to set the listen address or call `pyparsing_nested::parse_nested` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port pyparsing-nested` to check this endpoint against Python.

[pyparsing 3.3.3](https://pypi.org/project/pyparsing/3.3.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

括弧で入れ子になった単語列を解析。Python原版の `pyparsing.nested_expr` に対応します。英数字・下線・ハイフン・ドットを単語として扱い、無視する式は指定しません。全体を1組の括弧で囲み、深さは64段までです。

ワークスペースのルートで起動

```sh
cargo run --locked -p pyparsing-nested
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"expression":"(root (left x-y) (right))"}' \
  http://127.0.0.1:8140/parse-nested
```

応答例

```json
["root",["left","x-y"],["right"]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pyparsing_nested::parse_nested` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port pyparsing-nested` を付けると単体で検証できます。

[pyparsing 3.3.3](https://pypi.org/project/pyparsing/3.3.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
