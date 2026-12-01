# fpdf2-points

[English](#english) · [日本語](#日本語)

## English

Convert PDF layout lengths to points. The reference is `fpdf.util.get_scale_factor`. Supports point, millimetre, centimetre and inch units using fpdf2's scale factors.

From the workspace root

```sh
cargo run --locked -p fpdf2-points
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"unit":"mm","values":[0,25.4,210]}' \
  http://127.0.0.1:8379/points
```

Example response

```json
[0.0,72.0,595.2755905511812]
```

Use `BIND_ADDR` to set the listen address or call `fpdf2_points::points` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port fpdf2-points` to check this endpoint against Python.

[fpdf2 2.9.0](https://pypi.org/project/fpdf2/2.9.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

PDFレイアウトの長さをポイントへ換算。Python原版の `fpdf.util.get_scale_factor` に対応します。ポイント・ミリメートル・センチメートル・インチの換算係数を適用します。

ワークスペースのルートで起動

```sh
cargo run --locked -p fpdf2-points
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"unit":"mm","values":[0,25.4,210]}' \
  http://127.0.0.1:8379/points
```

応答例

```json
[0.0,72.0,595.2755905511812]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `fpdf2_points::points` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port fpdf2-points` を付けると単体で検証できます。

[fpdf2 2.9.0](https://pypi.org/project/fpdf2/2.9.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
