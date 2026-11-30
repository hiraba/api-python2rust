# dateutil-shift

[English](#english) · [日本語](#日本語)

## English

Shift calendar dates using relative months, years and days. `dateutil.relativedelta.relativedelta` is the Python reference. Use ISO calendar dates from year 1 to 9999. Relative years/months apply first with month-end clamping, then signed days. Time of day, time zones and absolute-field replacements are outside this endpoint.

From the workspace root

```sh
cargo run --locked -p dateutil-shift
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"date":"2024-01-31","months":1}' \
  http://127.0.0.1:8045/shift-date
```

Example response

```json
"2024-02-29"
```

Use `BIND_ADDR` to change the listener or call `dateutil_shift::shift_date` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port dateutil-shift`.

[python-dateutil 4.0.0](https://pypi.org/project/python-dateutil/4.0.0/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

年・月・日の相対加算で月末とうるう年に対応。`dateutil.relativedelta.relativedelta` を移植しました。1〜9999年のISO日付が対象です。年と月を加えて月末を調整し、その後で符号付きの日数を加えます。対象はタイムゾーンや時刻を持たない暦日です。

ワークスペースのルートから起動

```sh
cargo run --locked -p dateutil-shift
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"date":"2024-01-31","months":1}' \
  http://127.0.0.1:8045/shift-date
```

応答例

```json
"2024-02-29"
```

待受先は `BIND_ADDR` で変更できます。Rustからは `dateutil_shift::shift_date` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port dateutil-shift` で選択できます。

[python-dateutil 4.0.0](https://pypi.org/project/python-dateutil/4.0.0/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)
