# openpyxl-ranges

[English](#english) · [日本語](#日本語)

## English

Decode Excel A1 cell, row and column ranges. `openpyxl.utils.cell.range_boundaries` is the Python reference. Use one cell, an A1 rectangle, a whole-column range or a whole-row range. Column names have 1–3 ASCII letters and row numbers fit u32. The four entries are min column, min row, max column, max row. Unspecified dimensions are null.

From the workspace root

```sh
cargo run --locked -p openpyxl-ranges
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"range":"$B$2:D10"}' \
  http://127.0.0.1:8046/range-boundaries
```

Example response

```json
[2,2,4,10]
```

Use `BIND_ADDR` to change the listener or call `openpyxl_ranges::range_boundaries` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port openpyxl-ranges`.

[openpyxl 3.1.5](https://pypi.org/project/openpyxl/3.1.5/) · [MIT](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

Excelのセル・行・列のA1範囲を数値化。`openpyxl.utils.cell.range_boundaries` を移植しました。セル・矩形・列全体・行全体のA1範囲を指定できます。列名は英字1〜3文字、行番号はu32です。出力は始点列・始点行・終点列・終点行で、省略された次元はnullです。

ワークスペースのルートから起動

```sh
cargo run --locked -p openpyxl-ranges
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"range":"$B$2:D10"}' \
  http://127.0.0.1:8046/range-boundaries
```

応答例

```json
[2,2,4,10]
```

待受先は `BIND_ADDR` で変更できます。Rustからは `openpyxl_ranges::range_boundaries` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port openpyxl-ranges` で選択できます。

[openpyxl 3.1.5](https://pypi.org/project/openpyxl/3.1.5/) · [MIT](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)
