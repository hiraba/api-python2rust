# affine-transform

[English](#english) · [日本語](#日本語)

## English

Transform points with a two-dimensional affine matrix. The reference is `affine.Affine.__matmul__`. Applies six row-major coefficients to a batch of (x, y) points and rejects non-finite output.

From the workspace root

```sh
cargo run --locked -p affine-transform
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"matrix":[2,0,3,0,-1,4],"points":[[1,2],[-1,0]]}' \
  http://127.0.0.1:8167/transform-points
```

Example response

```json
[[5.0,2.0],[1.0,4.0]]
```

Use `BIND_ADDR` to set the listen address or call `affine_transform::transform_points` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port affine-transform` to check this endpoint against Python.

[affine 3.0.1](https://pypi.org/project/affine/3.0.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

2次元アフィン行列で座標を変換。Python原版の `affine.Affine.__matmul__` に対応します。行優先の6係数で複数の(x, y)座標を一括変換し、有限値の結果を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p affine-transform
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"matrix":[2,0,3,0,-1,4],"points":[[1,2],[-1,0]]}' \
  http://127.0.0.1:8167/transform-points
```

応答例

```json
[[5.0,2.0],[1.0,4.0]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `affine_transform::transform_points` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port affine-transform` を付けると単体で検証できます。

[affine 3.0.1](https://pypi.org/project/affine/3.0.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
