# xlwt-cell-address

[English](#english) · [日本語](#日本語)

## English

Format an Excel A1 cell address. The reference is `xlwt.Utils.rowcol_to_cell`. Formats zero-based BIFF8 coordinates with optional absolute row and column markers.

From the workspace root

```sh
cargo run --locked -p xlwt-cell-address
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"row":18,"column":27,"row_abs":true,"col_abs":false}' \
  http://127.0.0.1:8255/cell-address
```

Example response

```json
"AB$19"
```

Use `BIND_ADDR` to set the listen address or call `xlwt_cell_address::cell_address` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port xlwt-cell-address` to check this endpoint against Python.

[xlwt 1.3.0](https://pypi.org/project/xlwt/1.3.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Excelのセル番地をA1形式に変換。Python原版の `xlwt.Utils.rowcol_to_cell` に対応します。BIFF8の行列を0始まりで受け取り、行・列の絶対参照を指定できます。

ワークスペースのルートで起動

```sh
cargo run --locked -p xlwt-cell-address
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"row":18,"column":27,"row_abs":true,"col_abs":false}' \
  http://127.0.0.1:8255/cell-address
```

応答例

```json
"AB$19"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `xlwt_cell_address::cell_address` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port xlwt-cell-address` を付けると単体で検証できます。

[xlwt 1.3.0](https://pypi.org/project/xlwt/1.3.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
