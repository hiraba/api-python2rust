# xlrd-serial-date

[English](#english) · [日本語](#日本語)

## English

Convert an Excel serial date to a timestamp. The reference is `xlrd.xldate.xldate_as_datetime`. Accepts nonnegative serials through year 9999 in either Excel date system, with millisecond resolution.

From the workspace root

```sh
cargo run --locked -p xlrd-serial-date
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"serial":61.5,"datemode":0}' \
  http://127.0.0.1:8254/serial-date
```

Example response

```json
"1900-03-01T12:00:00.000"
```

Use `BIND_ADDR` to set the listen address or call `xlrd_serial_date::serial_date` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port xlrd-serial-date` to check this endpoint against Python.

[xlrd 2.0.2](https://pypi.org/project/xlrd/2.0.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Excelの日付シリアル値を日時に変換。Python原版の `xlrd.xldate.xldate_as_datetime` に対応します。1900年式と1904年式に対応し、ミリ秒まで変換します。

ワークスペースのルートで起動

```sh
cargo run --locked -p xlrd-serial-date
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"serial":61.5,"datemode":0}' \
  http://127.0.0.1:8254/serial-date
```

応答例

```json
"1900-03-01T12:00:00.000"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `xlrd_serial_date::serial_date` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port xlrd-serial-date` を付けると単体で検証できます。

[xlrd 2.0.2](https://pypi.org/project/xlrd/2.0.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
