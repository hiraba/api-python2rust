# louvain-modularity

[English](#english) · [日本語](#日本語)

## English

Measure graph partition modularity. The reference is `community.modularity`. Scores undirected graphs with finite positive edge weights, self-loops and one community label per vertex. Each unordered edge must occur once.

From the workspace root

```sh
cargo run --locked -p louvain-modularity
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"communities":["a","a","b","b"],"edges":[[0,1,2],[1,2,1],[2,3,2]]}' \
  http://127.0.0.1:8173/modularity
```

Example response

```json
0.30000000000000004
```

Use `BIND_ADDR` to set the listen address or call `louvain_modularity::modularity` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port louvain-modularity` to check this endpoint against Python.

[python-louvain 0.16](https://pypi.org/project/python-louvain/0.16/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

グラフの分割に対するモジュラリティを計算。Python原版の `community.modularity` に対応します。有限の正の重みを持つ無向グラフを評価します。自己ループに対応し、各頂点に所属ラベルを指定します。同じ辺は1回までです。

ワークスペースのルートで起動

```sh
cargo run --locked -p louvain-modularity
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"communities":["a","a","b","b"],"edges":[[0,1,2],[1,2,1],[2,3,2]]}' \
  http://127.0.0.1:8173/modularity
```

応答例

```json
0.30000000000000004
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `louvain_modularity::modularity` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port louvain-modularity` を付けると単体で検証できます。

[python-louvain 0.16](https://pypi.org/project/python-louvain/0.16/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
