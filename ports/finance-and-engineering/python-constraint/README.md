# python-constraint-distinct-assignments

[English](#english) · [日本語](#日本語)

## English

Enumerate all-different assignments. The reference is `constraint.AllDifferentConstraint`. Takes one integer domain per variable and returns lexicographically sorted assignments. Supports up to ten variables and 100,000 candidate combinations.

From the workspace root

```sh
cargo run --locked -p python-constraint-distinct-assignments
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"domains":[[1,2],[1,2],[2,3]]}' \
  http://127.0.0.1:8412/distinct-assignments
```

Example response

```json
[[1,2,3],[2,1,3]]
```

Use `BIND_ADDR` to set the listen address or call `python_constraint_distinct_assignments::distinct_assignments` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port python-constraint-distinct-assignments` to check this endpoint against Python.

[python-constraint 1.4.0](https://pypi.org/project/python-constraint/1.4.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

全変数が異なる整数割り当てを列挙。Python原版の `constraint.AllDifferentConstraint` に対応します。各変数の整数候補から解を辞書順で返します。最大10変数・候補の直積10万通りまで対応します。

ワークスペースのルートで起動

```sh
cargo run --locked -p python-constraint-distinct-assignments
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"domains":[[1,2],[1,2],[2,3]]}' \
  http://127.0.0.1:8412/distinct-assignments
```

応答例

```json
[[1,2,3],[2,1,3]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `python_constraint_distinct_assignments::distinct_assignments` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port python-constraint-distinct-assignments` を付けると単体で検証できます。

[python-constraint 1.4.0](https://pypi.org/project/python-constraint/1.4.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
