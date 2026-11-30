# skimage-intensity

[English](#english) · [日本語](#日本語)

## English

Rescale and clip floating-point pixel intensities. The reference is `skimage.exposure.rescale_intensity`. Supply explicit finite increasing or equal input and output limits. Constant input ranges clip directly into the output range.

From the workspace root

```sh
cargo run --locked -p skimage-intensity
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"pixels":[0,50,100,150],"in_range":[0,100],"out_range":[0,1]}' \
  http://127.0.0.1:8073/rescale
```

Example response

```json
[0.0,0.5,1.0,1.0]
```

Use `BIND_ADDR` to set the listen address or call `skimage_intensity::rescale` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port skimage-intensity` to check this endpoint against Python.

[scikit-image 0.26.0](https://pypi.org/project/scikit-image/0.26.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

浮動小数点画素の強度変換とクリップ。Python原版の `skimage.exposure.rescale_intensity` に対応します。入出力の範囲を有限の数値で指定します。両端が同じ入力範囲では出力範囲へ直接クリップします。

ワークスペースのルートで起動

```sh
cargo run --locked -p skimage-intensity
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"pixels":[0,50,100,150],"in_range":[0,100],"out_range":[0,1]}' \
  http://127.0.0.1:8073/rescale
```

応答例

```json
[0.0,0.5,1.0,1.0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `skimage_intensity::rescale` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port skimage-intensity` を付けると単体で検証できます。

[scikit-image 0.26.0](https://pypi.org/project/scikit-image/0.26.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
