# branca-color-ramp

[English](#english) · [日本語](#日本語)

## English

Interpolate a piecewise RGBA color ramp. The reference is `branca.colormap.LinearColormap.rgba_bytes_tuple`. Accepts strictly increasing stops with 8-bit RGBA colors. Values outside the domain use endpoint colors.

From the workspace root

```sh
cargo run --locked -p branca-color-ramp
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"stops":[0,1],"colors":[[0,0,0,255],[255,128,0,127]],"values":[0,0.5,1]}' \
  http://127.0.0.1:8289/color-ramp
```

Example response

```json
[[0,0,0,255],[127,64,0,191],[255,128,0,127]]
```

Use `BIND_ADDR` to set the listen address or call `branca_color_ramp::color_ramp` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port branca-color-ramp` to check this endpoint against Python.

[branca 0.8.2](https://pypi.org/project/branca/0.8.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

区分線形のRGBAカラーランプを補間。Python原版の `branca.colormap.LinearColormap.rgba_bytes_tuple` に対応します。単調増加の位置と8ビットRGBA色を指定し、範囲外の値には端の色を使用します。

ワークスペースのルートで起動

```sh
cargo run --locked -p branca-color-ramp
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"stops":[0,1],"colors":[[0,0,0,255],[255,128,0,127]],"values":[0,0.5,1]}' \
  http://127.0.0.1:8289/color-ramp
```

応答例

```json
[[0,0,0,255],[127,64,0,191],[255,128,0,127]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `branca_color_ramp::color_ramp` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port branca-color-ramp` を付けると単体で検証できます。

[branca 0.8.2](https://pypi.org/project/branca/0.8.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
