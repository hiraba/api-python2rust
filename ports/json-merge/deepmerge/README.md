# deepmerge-always

[English](#english) · [日本語](#日本語)

## English

Merge nested mappings and concatenate JSON lists. The reference is `deepmerge.always_merger.merge`. Applies the default always_merger strategies to JSON data. Returns a new value and lets the right operand replace conflicting scalar or collection types.

From the workspace root

```sh
cargo run --locked -p deepmerge-always
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"base":{"tags":["a"],"config":{"x":1}},"overlay":{"tags":["b"],"config":{"y":2}}}' \
  http://127.0.0.1:8123/combine
```

Example response

```json
{"tags":["a","b"],"config":{"x":1,"y":2}}
```

Use `BIND_ADDR` to set the listen address or call `deepmerge_always::combine` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port deepmerge-always` to check this endpoint against Python.

[deepmerge 4.0.1](https://pypi.org/project/deepmerge/4.0.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

入れ子のマップの統合とJSON配列の連結。Python原版の `deepmerge.always_merger.merge` に対応します。JSONデータにalways_mergerの既定規則を適用します。結果は新しい値として返し、スカラーや異なる型の競合では右側で置き換えます。

ワークスペースのルートで起動

```sh
cargo run --locked -p deepmerge-always
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"base":{"tags":["a"],"config":{"x":1}},"overlay":{"tags":["b"],"config":{"y":2}}}' \
  http://127.0.0.1:8123/combine
```

応答例

```json
{"tags":["a","b"],"config":{"x":1,"y":2}}
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `deepmerge_always::combine` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port deepmerge-always` を付けると単体で検証できます。

[deepmerge 4.0.1](https://pypi.org/project/deepmerge/4.0.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
