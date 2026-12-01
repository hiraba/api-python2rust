# pdfminer-six-page-transform

[English](#english) · [日本語](#日本語)

## English

Transform a PDF point. The reference is `pdfminer.utils.apply_matrix_pt`. Applies the six PDF affine matrix coefficients to a point and returns its two page coordinates.

From the workspace root

```sh
cargo run --locked -p pdfminer-six-page-transform
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"matrix":[0,1,-1,0,10,20],"point":[3,4]}' \
  http://127.0.0.1:8377/page-transform
```

Example response

```json
[6,23]
```

Use `BIND_ADDR` to set the listen address or call `pdfminer_six_page_transform::page_transform` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port pdfminer-six-page-transform` to check this endpoint against Python.

[pdfminer.six 20260107](https://pypi.org/project/pdfminer.six/20260107/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

PDFの点を座標変換。Python原版の `pdfminer.utils.apply_matrix_pt` に対応します。6要素のアフィン行列を1点に適用し、変換後のページ座標を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pdfminer-six-page-transform
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"matrix":[0,1,-1,0,10,20],"point":[3,4]}' \
  http://127.0.0.1:8377/page-transform
```

応答例

```json
[6,23]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pdfminer_six_page_transform::page_transform` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port pdfminer-six-page-transform` を付けると単体で検証できます。

[pdfminer.six 20260107](https://pypi.org/project/pdfminer.six/20260107/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
