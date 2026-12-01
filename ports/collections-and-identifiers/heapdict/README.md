# heapdict-priority-drain

[English](#english) · [日本語](#日本語)

## English

Drain an updatable priority queue. The reference is `heapdict.heapdict.popitem`. Applies ordered key/priority assignments then returns items in increasing priority order. Final priorities must be unique.

From the workspace root

```sh
cargo run --locked -p heapdict-priority-drain
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"updates":[["upload",5],["fetch",2],["upload",1]]}' \
  http://127.0.0.1:8387/priority-drain
```

Example response

```json
[["upload",1],["fetch",2]]
```

Use `BIND_ADDR` to set the listen address or call `heapdict_priority_drain::priority_drain` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port heapdict-priority-drain` to check this endpoint against Python.

[heapdict 1.0.1](https://pypi.org/project/heapdict/1.0.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

更新可能な優先度キューを取り出す。Python原版の `heapdict.heapdict.popitem` に対応します。順に優先度を設定し、最後に低い値から取り出します。最終優先度は重複不可です。

ワークスペースのルートで起動

```sh
cargo run --locked -p heapdict-priority-drain
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"updates":[["upload",5],["fetch",2],["upload",1]]}' \
  http://127.0.0.1:8387/priority-drain
```

応答例

```json
[["upload",1],["fetch",2]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `heapdict_priority_drain::priority_drain` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port heapdict-priority-drain` を付けると単体で検証できます。

[heapdict 1.0.1](https://pypi.org/project/heapdict/1.0.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
