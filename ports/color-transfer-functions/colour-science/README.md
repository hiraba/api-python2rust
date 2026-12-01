# colour-srgb-linear

[English](#english) · [日本語](#日本語)

## English

Decode nonlinear sRGB to linear light. The reference is `colour.models.eotf_sRGB`. Applies the standard sRGB electro-optical transfer function to normalized input channels in [0, 1].

From the workspace root

```sh
cargo run --locked -p colour-srgb-linear
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"channels":[0,1]}' \
  http://127.0.0.1:8195/linear-srgb
```

Example response

```json
[0.0,1.0]
```

Use `BIND_ADDR` to set the listen address or call `colour_srgb_linear::linear_srgb` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port colour-srgb-linear` to check this endpoint against Python.

[colour-science 0.4.7](https://pypi.org/project/colour-science/0.4.7/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

sRGBを線形光の値に変換。Python原版の `colour.models.eotf_sRGB` に対応します。0〜1に正規化した各チャンネルにsRGBの電気光伝達関数を適用します。

ワークスペースのルートで起動

```sh
cargo run --locked -p colour-srgb-linear
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"channels":[0,1]}' \
  http://127.0.0.1:8195/linear-srgb
```

応答例

```json
[0.0,1.0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `colour_srgb_linear::linear_srgb` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port colour-srgb-linear` を付けると単体で検証できます。

[colour-science 0.4.7](https://pypi.org/project/colour-science/0.4.7/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
