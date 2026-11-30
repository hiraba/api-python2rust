# xlsxwriter-cell

[English](#english) · [日本語](#日本語)

## English

Encode zero-based positions as Excel A1 references. The reference is `xlsxwriter.utility.xl_rowcol_to_cell`. Supports the Excel worksheet grid and independent absolute row and column markers.

From the workspace root

```sh
cargo run --locked -p xlsxwriter-cell
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"row":4,"column":27,"absolute_row":true,"absolute_column":true}' \
  http://127.0.0.1:8082/cell
```

Example response

```json
"$AB$5"
```

Use `BIND_ADDR` to set the listen address or call `xlsxwriter_cell::cell` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port xlsxwriter-cell` to check this endpoint against Python.

[xlsxwriter 3.3.5](https://pypi.org/project/xlsxwriter/3.3.5/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

ゼロ基準の行列番号をExcelのA1参照に変換。Python原版の `xlsxwriter.utility.xl_rowcol_to_cell` に対応します。Excelワークシートの範囲を扱い、行と列をそれぞれ絶対参照にできます。

ワークスペースのルートで起動

```sh
cargo run --locked -p xlsxwriter-cell
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"row":4,"column":27,"absolute_row":true,"absolute_column":true}' \
  http://127.0.0.1:8082/cell
```

応答例

```json
"$AB$5"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `xlsxwriter_cell::cell` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port xlsxwriter-cell` を付けると単体で検証できます。

[xlsxwriter 3.3.5](https://pypi.org/project/xlsxwriter/3.3.5/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
