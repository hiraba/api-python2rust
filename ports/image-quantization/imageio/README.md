# imageio-quantize

[English](#english) · [日本語](#日本語)

## English

Quantize normalized floating-point image samples. The reference is `imageio.core.util.image_as_uint`. Converts a nonempty flat list of float64 samples in [0,1] to eight- or sixteen-bit intensities using ImageIO rounding.

From the workspace root

```sh
cargo run --locked -p imageio-quantize
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"pixels":[0,0.25,0.5,0.75,1],"bits":8}' \
  http://127.0.0.1:8224/quantize
```

Example response

```json
[0,64,127,191,255]
```

Use `BIND_ADDR` to set the listen address or call `imageio_quantize::quantize` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port imageio-quantize` to check this endpoint against Python.

[imageio 2.38.2](https://pypi.org/project/imageio/2.38.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

正規化した浮動小数点画素を整数化。Python原版の `imageio.core.util.image_as_uint` に対応します。0〜1のfloat64画素からなる空でない配列をImageIOの丸め規則で8または16ビットの強度値に変換します。

ワークスペースのルートで起動

```sh
cargo run --locked -p imageio-quantize
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"pixels":[0,0.25,0.5,0.75,1],"bits":8}' \
  http://127.0.0.1:8224/quantize
```

応答例

```json
[0,64,127,191,255]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `imageio_quantize::quantize` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port imageio-quantize` を付けると単体で検証できます。

[imageio 2.38.2](https://pypi.org/project/imageio/2.38.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
