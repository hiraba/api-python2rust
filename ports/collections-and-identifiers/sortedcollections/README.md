# sortedcollections-value-order

[English](#english) · [日本語](#日本語)

## English

Order dictionary entries by value. The reference is `sortedcollections.ValueSortedDict`. Accepts unique keys and integer values in insertion order. Entries with equal values retain their insertion order.

From the workspace root

```sh
cargo run --locked -p sortedcollections-value-order
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"items":[["tea",3],["water",1],["milk",2]]}' \
  http://127.0.0.1:8386/value-order
```

Example response

```json
[["water",1],["milk",2],["tea",3]]
```

Use `BIND_ADDR` to set the listen address or call `sortedcollections_value_order::value_order` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port sortedcollections-value-order` to check this endpoint against Python.

[sortedcollections 2.1.0](https://pypi.org/project/sortedcollections/2.1.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

辞書の項目を値で並べる。Python原版の `sortedcollections.ValueSortedDict` に対応します。重複しないキーと整数値を受け取り、値が同じ場合は挿入順を保ちます。

ワークスペースのルートで起動

```sh
cargo run --locked -p sortedcollections-value-order
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"items":[["tea",3],["water",1],["milk",2]]}' \
  http://127.0.0.1:8386/value-order
```

応答例

```json
[["water",1],["milk",2],["tea",3]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `sortedcollections_value_order::value_order` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port sortedcollections-value-order` を付けると単体で検証できます。

[sortedcollections 2.1.0](https://pypi.org/project/sortedcollections/2.1.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
