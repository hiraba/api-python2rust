# portion-interval-union

[English](#english) · [日本語](#日本語)

## English

Union half-open intervals. The reference is `portion.closedopen / Interval.__or__`. Combines overlapping or touching integer intervals, discarding empty intervals and returning sorted disjoint bounds.

From the workspace root

```sh
cargo run --locked -p portion-interval-union
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"intervals":[[5,8],[1,4],[4,6],[10,12]]}' \
  http://127.0.0.1:8384/interval-union
```

Example response

```json
[[1,8],[10,12]]
```

Use `BIND_ADDR` to set the listen address or call `portion_interval_union::interval_union` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port portion-interval-union` to check this endpoint against Python.

[portion 2.6.3](https://pypi.org/project/portion/2.6.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

半開区間の和集合を計算。Python原版の `portion.closedopen / Interval.__or__` に対応します。重複・隣接する整数区間を結合し、空区間を除いて始点順に返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p portion-interval-union
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"intervals":[[5,8],[1,4],[4,6],[10,12]]}' \
  http://127.0.0.1:8384/interval-union
```

応答例

```json
[[1,8],[10,12]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `portion_interval_union::interval_union` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port portion-interval-union` を付けると単体で検証できます。

[portion 2.6.3](https://pypi.org/project/portion/2.6.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
