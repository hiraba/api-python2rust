# business-calendar-business-offset

[English](#english) · [日本語](#日本語)

## English

Add business days to a date. The reference is `business_calendar.Calendar.addbusdays`. Monday to Friday are workdays. Supply ISO dates for additional holidays and a signed offset of up to 10,000 working days.

From the workspace root

```sh
cargo run --locked -p business-calendar-business-offset
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"date":"2024-02-29","holidays":["2024-03-01"],"offset":1}' \
  http://127.0.0.1:8406/business-offset
```

Example response

```json
"2024-03-04"
```

Use `BIND_ADDR` to set the listen address or call `business_calendar_business_offset::business_offset` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port business-calendar-business-offset` to check this endpoint against Python.

[business-calendar 0.2.1](https://pypi.org/project/business-calendar/0.2.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

日付に営業日を加算。Python原版の `business_calendar.Calendar.addbusdays` に対応します。月曜から金曜を営業日とし、ISO形式の休業日と前後1万営業日以内の移動を指定します。

ワークスペースのルートで起動

```sh
cargo run --locked -p business-calendar-business-offset
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"date":"2024-02-29","holidays":["2024-03-01"],"offset":1}' \
  http://127.0.0.1:8406/business-offset
```

応答例

```json
"2024-03-04"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `business_calendar_business_offset::business_offset` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port business-calendar-business-offset` を付けると単体で検証できます。

[business-calendar 0.2.1](https://pypi.org/project/business-calendar/0.2.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
