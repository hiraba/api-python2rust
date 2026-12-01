# mccabe-graph-complexity

[English](#english) · [日本語](#日本語)

## English

Measure control-flow graph complexity. The reference is `mccabe.PathGraph.complexity`. Replays PathGraph.connect in input order. Each connection clears the destination’s prior outgoing edges, matching the upstream graph builder.

From the workspace root

```sh
cargo run --locked -p mccabe-graph-complexity
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"edges":[["entry","yes"],["entry","no"],["yes","done"],["no","done"]]}' \
  http://127.0.0.1:8357/graph-complexity
```

Example response

```json
2
```

Use `BIND_ADDR` to set the listen address or call `mccabe_graph_complexity::graph_complexity` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port mccabe-graph-complexity` to check this endpoint against Python.

[mccabe 0.7.0](https://pypi.org/project/mccabe/0.7.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

制御フローグラフの複雑度を計算。Python原版の `mccabe.PathGraph.complexity` に対応します。入力順に辺を追加し、接続先の既存の出辺をクリアする原版の挙動を再現します。

ワークスペースのルートで起動

```sh
cargo run --locked -p mccabe-graph-complexity
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"edges":[["entry","yes"],["entry","no"],["yes","done"],["no","done"]]}' \
  http://127.0.0.1:8357/graph-complexity
```

応答例

```json
2
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `mccabe_graph_complexity::graph_complexity` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port mccabe-graph-complexity` を付けると単体で検証できます。

[mccabe 0.7.0](https://pypi.org/project/mccabe/0.7.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
