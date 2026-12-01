# pytransform3d-axis-angle

[English](#english) · [日本語](#日本語)

## English

Convert an axis-angle rotation to a matrix. The reference is `pytransform3d.rotations.matrix_from_axis_angle`. Returns nine row-major elements for a 3D axis and an angle in radians.

From the workspace root

```sh
cargo run --locked -p pytransform3d-axis-angle
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"axis":[0,0,2],"angle":1.5}' \
  http://127.0.0.1:8284/axis-angle
```

Example response

```json
[0.0707372016677029,-0.9974949866040544,0.0,0.9974949866040544,0.0707372016677029,0.0,0.0,0.0,1.0]
```

Use `BIND_ADDR` to set the listen address or call `pytransform3d_axis_angle::axis_angle` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port pytransform3d-axis-angle` to check this endpoint against Python.

[pytransform3d 3.18.0](https://pypi.org/project/pytransform3d/3.18.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

軸角表現を回転行列に変換。Python原版の `pytransform3d.rotations.matrix_from_axis_angle` に対応します。3次元の回転軸とラジアン角から、行優先の9要素を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pytransform3d-axis-angle
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"axis":[0,0,2],"angle":1.5}' \
  http://127.0.0.1:8284/axis-angle
```

応答例

```json
[0.0707372016677029,-0.9974949866040544,0.0,0.9974949866040544,0.0707372016677029,0.0,0.0,0.0,1.0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pytransform3d_axis_angle::axis_angle` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port pytransform3d-axis-angle` を付けると単体で検証できます。

[pytransform3d 3.18.0](https://pypi.org/project/pytransform3d/3.18.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
