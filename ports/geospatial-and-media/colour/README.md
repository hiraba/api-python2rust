# colour-rgb-hsl

[English](#english) · [日本語](#日本語)

## English

Convert normalized RGB to HSL. The reference is `colour.rgb2hsl`. Returns hue in turns, saturation and lightness in [0,1].

From the workspace root

```sh
cargo run --locked -p colour-rgb-hsl
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"rgb":[0.2,0.6,0.4]}' \
  http://127.0.0.1:8350/rgb-hsl
```

Example response

```json
[0.41666666666666663,0.49999999999999994,0.4]
```

Use `BIND_ADDR` to set the listen address or call `colour_rgb_hsl::rgb_hsl` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port colour-rgb-hsl` to check this endpoint against Python.

[colour 0.1.5](https://pypi.org/project/colour/0.1.5/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

RGBをHSLに変換。Python原版の `colour.rgb2hsl` に対応します。0〜1のRGBを、回転数で表す色相・彩度・明度に変換します。

ワークスペースのルートで起動

```sh
cargo run --locked -p colour-rgb-hsl
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"rgb":[0.2,0.6,0.4]}' \
  http://127.0.0.1:8350/rgb-hsl
```

応答例

```json
[0.41666666666666663,0.49999999999999994,0.4]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `colour_rgb_hsl::rgb_hsl` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port colour-rgb-hsl` を付けると単体で検証できます。

[colour 0.1.5](https://pypi.org/project/colour/0.1.5/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
