# pdfplumber-box-overlap

[English](#english) · [日本語](#日本語)

## English

Intersect PDF bounding boxes. The reference is `pdfplumber.utils.geometry.get_bbox_overlap`. Includes shared edges and returns null when the boxes only touch at a corner or are disjoint.

From the workspace root

```sh
cargo run --locked -p pdfplumber-box-overlap
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"first":[0,0,5,4],"second":[3,1,7,5]}' \
  http://127.0.0.1:8378/box-overlap
```

Example response

```json
[3.0,1.0,5.0,4.0]
```

Use `BIND_ADDR` to set the listen address or call `pdfplumber_box_overlap::box_overlap` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port pdfplumber-box-overlap` to check this endpoint against Python.

[pdfplumber 0.11.11](https://pypi.org/project/pdfplumber/0.11.11/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

PDFの境界ボックスの交差を求める。Python原版の `pdfplumber.utils.geometry.get_bbox_overlap` に対応します。共有辺を交差に含み、頂点だけの接触または非交差ではnullを返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pdfplumber-box-overlap
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"first":[0,0,5,4],"second":[3,1,7,5]}' \
  http://127.0.0.1:8378/box-overlap
```

応答例

```json
[3.0,1.0,5.0,4.0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pdfplumber_box_overlap::box_overlap` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port pdfplumber-box-overlap` を付けると単体で検証できます。

[pdfplumber 0.11.11](https://pypi.org/project/pdfplumber/0.11.11/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
