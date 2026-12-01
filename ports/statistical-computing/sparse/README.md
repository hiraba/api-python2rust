# sparse-coalesce-coordinates

[English](#english) · [日本語](#日本語)

## English

Coalesce coordinate-format sparse entries. The reference is `sparse.COO`. Combines integer entries at identical 2D coordinates and prunes zeros, returning row-sorted coordinate/value triples.

From the workspace root

```sh
cargo run --locked -p sparse-coalesce-coordinates
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"shape":[3,4],"entries":[[2,3,1],[0,2,5],[2,3,-1],[0,2,4]]}' \
  http://127.0.0.1:8342/coalesce-coordinates
```

Example response

```json
[[0,2,9]]
```

Use `BIND_ADDR` to set the listen address or call `sparse_coalesce_coordinates::coalesce_coordinates` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port sparse-coalesce-coordinates` to check this endpoint against Python.

[sparse 0.19.3](https://pypi.org/project/sparse/0.19.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

疎行列の重複座標を集約。Python原版の `sparse.COO` に対応します。同じ座標の整数値を加算し、ゼロを除いて行・列順に三つ組で返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p sparse-coalesce-coordinates
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"shape":[3,4],"entries":[[2,3,1],[0,2,5],[2,3,-1],[0,2,4]]}' \
  http://127.0.0.1:8342/coalesce-coordinates
```

応答例

```json
[[0,2,9]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `sparse_coalesce_coordinates::coalesce_coordinates` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port sparse-coalesce-coordinates` を付けると単体で検証できます。

[sparse 0.19.3](https://pypi.org/project/sparse/0.19.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
