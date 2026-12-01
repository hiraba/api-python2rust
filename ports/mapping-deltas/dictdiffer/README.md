# dictdiffer-map-operations

[English](#english) · [日本語](#日本語)

## English

Compute changes between string maps. The reference is `dictdiffer.diff`. Returns key-sorted change, add and remove entries for flat maps with simple keys.

From the workspace root

```sh
cargo run --locked -p dictdiffer-map-operations
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"before":{"a":"1","b":"2"},"after":{"b":"3","c":"4"}}' \
  http://127.0.0.1:8240/map-operations
```

Example response

```json
[["change","b",["2","3"]],["add","",[["c","4"]]],["remove","",[["a","1"]]]]
```

Use `BIND_ADDR` to set the listen address or call `dictdiffer_map_operations::map_operations` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port dictdiffer-map-operations` to check this endpoint against Python.

[dictdiffer 0.10.0](https://pypi.org/project/dictdiffer/0.10.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

文字列マップの差分操作を求める。Python原版の `dictdiffer.diff` に対応します。単純なキーを持つ平坦なマップについて、変更・追加・削除の項目をキー順に返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p dictdiffer-map-operations
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"before":{"a":"1","b":"2"},"after":{"b":"3","c":"4"}}' \
  http://127.0.0.1:8240/map-operations
```

応答例

```json
[["change","b",["2","3"]],["add","",[["c","4"]]],["remove","",[["a","1"]]]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `dictdiffer_map_operations::map_operations` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port dictdiffer-map-operations` を付けると単体で検証できます。

[dictdiffer 0.10.0](https://pypi.org/project/dictdiffer/0.10.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
