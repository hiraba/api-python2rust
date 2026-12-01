# pydot-directed-graph

[English](#english) · [日本語](#日本語)

## English

Serialize directed graphs to DOT. The reference is `pydot.Dot.to_string`. Emits named directed graphs with ordered edges. Graph and node names are bare ASCII identifiers excluding DOT keywords.

From the workspace root

```sh
cargo run --locked -p pydot-directed-graph
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"name":"Tea","edges":[["leaf","water"],["water","cup"]]}' \
  http://127.0.0.1:8411/directed-graph
```

Example response

```json
"digraph Tea {\nleaf -> water;\nwater -> cup;\n}\n"
```

Use `BIND_ADDR` to set the listen address or call `pydot_directed_graph::directed_graph` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port pydot-directed-graph` to check this endpoint against Python.

[pydot 4.0.1](https://pypi.org/project/pydot/4.0.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

有向グラフをDOT形式に変換。Python原版の `pydot.Dot.to_string` に対応します。DOT予約語を除くASCII識別子でグラフ名とノードを指定し、辺を入力順に出力します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pydot-directed-graph
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"name":"Tea","edges":[["leaf","water"],["water","cup"]]}' \
  http://127.0.0.1:8411/directed-graph
```

応答例

```json
"digraph Tea {\nleaf -> water;\nwater -> cup;\n}\n"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pydot_directed_graph::directed_graph` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port pydot-directed-graph` を付けると単体で検証できます。

[pydot 4.0.1](https://pypi.org/project/pydot/4.0.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
