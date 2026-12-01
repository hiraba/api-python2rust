# barcode-ean13

[English](#english) · [日本語](#日本語)

## English

Calculate the EAN-13 check digit. The reference is `barcode.EAN13.get_fullcode`. Accepts 12 ASCII digits or a 13-digit code whose final digit is recomputed.

From the workspace root

```sh
cargo run --locked -p barcode-ean13
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"digits":"400638133393"}' \
  http://127.0.0.1:8163/ean13
```

Example response

```json
"4006381333931"
```

Use `BIND_ADDR` to set the listen address or call `barcode_ean13::ean13` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port barcode-ean13` to check this endpoint against Python.

[python-barcode 0.16.1](https://pypi.org/project/python-barcode/0.16.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

EAN-13のチェックディジットを計算。Python原版の `barcode.EAN13.get_fullcode` に対応します。12桁または13桁の数字を受け取り、先頭12桁から末尾の検査数字を再計算します。

ワークスペースのルートで起動

```sh
cargo run --locked -p barcode-ean13
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"digits":"400638133393"}' \
  http://127.0.0.1:8163/ean13
```

応答例

```json
"4006381333931"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `barcode_ean13::ean13` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port barcode-ean13` を付けると単体で検証できます。

[python-barcode 0.16.1](https://pypi.org/project/python-barcode/0.16.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
