# ijson-items

[English](#english) · [日本語](#日本語)

## English

Collect JSON values at an ijson prefix. The reference is `ijson.items`. Takes a decoded JSON document. Dotted components visit object keys and the item component iterates array elements. An empty prefix selects the root. Use keys without dots or empty names.

From the workspace root

```sh
cargo run --locked -p ijson-items
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"document":{"books":[{"name":"Rust"},{"name":"Python"}]},"prefix":"books.item.name"}' \
  http://127.0.0.1:8180/select-items
```

Example response

```json
["Rust","Python"]
```

Use `BIND_ADDR` to set the listen address or call `ijson_items::select_items` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port ijson-items` to check this endpoint against Python.

[ijson 3.6.0](https://pypi.org/project/ijson/3.6.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

ijson形式のプレフィックスでJSON値を抽出。Python原版の `ijson.items` に対応します。JSON文書からドット区切りのキーをたどり、itemで配列要素を列挙します。空のプレフィックスはルートを選びます。キーにはドットと空文字列を使わないでください。

ワークスペースのルートで起動

```sh
cargo run --locked -p ijson-items
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"document":{"books":[{"name":"Rust"},{"name":"Python"}]},"prefix":"books.item.name"}' \
  http://127.0.0.1:8180/select-items
```

応答例

```json
["Rust","Python"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `ijson_items::select_items` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port ijson-items` を付けると単体で検証できます。

[ijson 3.6.0](https://pypi.org/project/ijson/3.6.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
