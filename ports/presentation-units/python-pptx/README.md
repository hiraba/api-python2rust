# pptx-length

[English](#english) · [日本語](#日本語)

## English

Convert PowerPoint shape and font measurements. The reference is `pptx.util.Emu`. Converts a signed EMU length to inches, millimeters, points and integral centipoints.

From the workspace root

```sh
cargo run --locked -p pptx-length
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"emu":914400}' \
  http://127.0.0.1:8164/convert-length
```

Example response

```json
[1.0,25.4,72.0,7200]
```

Use `BIND_ADDR` to set the listen address or call `pptx_length::convert_length` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port pptx-length` to check this endpoint against Python.

[python-pptx 1.0.2](https://pypi.org/project/python-pptx/1.0.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

PowerPointの図形寸法とフォント単位を変換。Python原版の `pptx.util.Emu` に対応します。符号付きEMU値をインチ・ミリメートル・ポイント・整数センチポイントに換算します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pptx-length
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"emu":914400}' \
  http://127.0.0.1:8164/convert-length
```

応答例

```json
[1.0,25.4,72.0,7200]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pptx_length::convert_length` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port pptx-length` を付けると単体で検証できます。

[python-pptx 1.0.2](https://pypi.org/project/python-pptx/1.0.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
