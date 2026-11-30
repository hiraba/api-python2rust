# fonttools-curve-bounds

[English](#english) · [日本語](#日本語)

## English

Find tight bounds of a cubic Bézier segment. The reference is `fontTools.misc.bezierTools.calcCubicBounds`. Four planar control points yield [min_x, min_y, max_x, max_y]. Coordinates must have magnitude at most one million. Uses FontTools' root tolerance.

From the workspace root

```sh
cargo run --locked -p fonttools-curve-bounds
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"points":[[0,0],[0,100],[100,100],[100,0]]}' \
  http://127.0.0.1:8137/cubic-bounds
```

Example response

```json
[0.0,-0.0,100,75.0]
```

Use `BIND_ADDR` to set the listen address or call `fonttools_curve_bounds::cubic_bounds` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port fonttools-curve-bounds` to check this endpoint against Python.

[fonttools 4.69.1](https://pypi.org/project/fonttools/4.69.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

3次ベジェ曲線の外接矩形を計算。Python原版の `fontTools.misc.bezierTools.calcCubicBounds` に対応します。4個の制御点から[min_x, min_y, max_x, max_y]を求めます。座標の絶対値は100万までで、導関数の根にはFontToolsの許容誤差を使います。

ワークスペースのルートで起動

```sh
cargo run --locked -p fonttools-curve-bounds
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"points":[[0,0],[0,100],[100,100],[100,0]]}' \
  http://127.0.0.1:8137/cubic-bounds
```

応答例

```json
[0.0,-0.0,100,75.0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `fonttools_curve_bounds::cubic_bounds` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port fonttools-curve-bounds` を付けると単体で検証できます。

[fonttools 4.69.1](https://pypi.org/project/fonttools/4.69.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
