# workalendar-weekday

[English](#english) · [日本語](#日本語)

## English

Find the nth weekday of a month. The reference is `workalendar.core.Calendar.get_nth_weekday_in_month`. Weekdays run from Monday=0 to Sunday=6. Uses calendar years 1 to 9999; a positive occurrence which does not exist returns null.

From the workspace root

```sh
cargo run --locked -p workalendar-weekday
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"year":2024,"month":2,"weekday":3,"n":5}' \
  http://127.0.0.1:8132/nth-weekday
```

Example response

```json
"2024-02-29"
```

Use `BIND_ADDR` to set the listen address or call `workalendar_weekday::nth_weekday` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port workalendar-weekday` to check this endpoint against Python.

[workalendar 17.0.0](https://pypi.org/project/workalendar/17.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

月内の第n曜日を算出。Python原版の `workalendar.core.Calendar.get_nth_weekday_in_month` に対応します。曜日は月曜0～日曜6、年は1～9999です。指定した正の回数に該当する日がない場合はnullを返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p workalendar-weekday
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"year":2024,"month":2,"weekday":3,"n":5}' \
  http://127.0.0.1:8132/nth-weekday
```

応答例

```json
"2024-02-29"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `workalendar_weekday::nth_weekday` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port workalendar-weekday` を付けると単体で検証できます。

[workalendar 17.0.0](https://pypi.org/project/workalendar/17.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
