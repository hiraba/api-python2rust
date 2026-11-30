# pypdf-transform

[English](#english) · [日本語](#日本語)

## English

Apply a sequence of PDF coordinate transforms. The reference is `pypdf.Transformation.apply_on`. Accepts scale, rotate (degrees) and translate operations in application order. Returns transformed 2D points, preserving input order.

From the workspace root

```sh
cargo run --locked -p pypdf-transform
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"operations":[{"op":"scale","x":2,"y":3},{"op":"translate","x":1,"y":-1}],"points":[[1,2],[0,0]]}' \
  http://127.0.0.1:8135/transform
```

Example response

```json
[[3.0,5.0],[1.0,-1.0]]
```

Use `BIND_ADDR` to set the listen address or call `pypdf_transform::transform` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port pypdf-transform` to check this endpoint against Python.

[pypdf 7.2.0](https://pypi.org/project/pypdf/7.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

PDF座標にアフィン変換を順に適用。Python原版の `pypdf.Transformation.apply_on` に対応します。拡大縮小・度単位の回転・平行移動を指定順に合成し、入力順で変換後の2次元座標を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pypdf-transform
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"operations":[{"op":"scale","x":2,"y":3},{"op":"translate","x":1,"y":-1}],"points":[[1,2],[0,0]]}' \
  http://127.0.0.1:8135/transform
```

応答例

```json
[[3.0,5.0],[1.0,-1.0]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pypdf_transform::transform` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port pypdf-transform` を付けると単体で検証できます。

[pypdf 7.2.0](https://pypi.org/project/pypdf/7.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
