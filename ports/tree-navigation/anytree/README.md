# anytree-walk

[English](#english) · [日本語](#日本語)

## English

Trace a tree path through its common ancestor. The reference is `anytree.Walker.walk`. Supply node-to-parent links with null for roots. Returns [upward nodes, common ancestor, downward nodes]. Both endpoints must have acyclic paths to the same root.

From the workspace root

```sh
cargo run --locked -p anytree-walk
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"parents":{"root":null,"a":"root","b":"root","c":"b"},"start":"a","end":"c"}' \
  http://127.0.0.1:8143/walk
```

Example response

```json
[["a"],"root",["b","c"]]
```

Use `BIND_ADDR` to set the listen address or call `anytree_walk::walk` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port anytree-walk` to check this endpoint against Python.

[anytree 2.13.0](https://pypi.org/project/anytree/2.13.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

共通祖先を経由する木の経路を取得。Python原版の `anytree.Walker.walk` に対応します。ノードから親への対応を指定し、根はnullとします。[上りのノード列, 共通祖先, 下りのノード列]を返します。両端から同じ根に至る経路に循環がないことが条件です。

ワークスペースのルートで起動

```sh
cargo run --locked -p anytree-walk
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"parents":{"root":null,"a":"root","b":"root","c":"b"},"start":"a","end":"c"}' \
  http://127.0.0.1:8143/walk
```

応答例

```json
[["a"],"root",["b","c"]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `anytree_walk::walk` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port anytree-walk` を付けると単体で検証できます。

[anytree 2.13.0](https://pypi.org/project/anytree/2.13.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
