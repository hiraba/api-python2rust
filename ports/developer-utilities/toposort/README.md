# toposort-dependency-layers

[English](#english) · [日本語](#日本語)

## English

Group tasks by dependency level. The reference is `toposort.toposort`. Accepts a string-keyed dependency graph, sorts each layer and detects cycles. Self-dependencies are ignored as upstream does.

From the workspace root

```sh
cargo run --locked -p toposort-dependency-layers
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"graph":{"ship":["build","test"],"test":["build"],"build":["src"]}}' \
  http://127.0.0.1:8296/dependency-layers
```

Example response

```json
[["src"],["build"],["test"],["ship"]]
```

Use `BIND_ADDR` to set the listen address or call `toposort_dependency_layers::dependency_layers` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port toposort-dependency-layers` to check this endpoint against Python.

[toposort 1.10](https://pypi.org/project/toposort/1.10/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

依存グラフを実行順の層に分割。Python原版の `toposort.toposort` に対応します。同じ層を名前順に並べ、循環を検出します。原版に合わせ自己依存は除外します。

ワークスペースのルートで起動

```sh
cargo run --locked -p toposort-dependency-layers
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"graph":{"ship":["build","test"],"test":["build"],"build":["src"]}}' \
  http://127.0.0.1:8296/dependency-layers
```

応答例

```json
[["src"],["build"],["test"],["ship"]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `toposort_dependency_layers::dependency_layers` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port toposort-dependency-layers` を付けると単体で検証できます。

[toposort 1.10](https://pypi.org/project/toposort/1.10/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
