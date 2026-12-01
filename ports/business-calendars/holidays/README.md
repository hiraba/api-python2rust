# holidays-working-day

[English](#english) · [日本語](#日本語)

## English

Offset a date by working days. The reference is `holidays.HolidayBase.get_nth_working_day`. Uses a supplied set of holidays and a Saturday/Sunday weekend. Accepts offsets from −3660 to 3660 and four-digit positive calendar years.

From the workspace root

```sh
cargo run --locked -p holidays-working-day
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"date":"2025-05-02","offset":1,"holidays":["2025-05-05"]}' \
  http://127.0.0.1:8188/working-day
```

Example response

```json
"2025-05-06"
```

Use `BIND_ADDR` to set the listen address or call `holidays_working_day::working_day` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port holidays-working-day` to check this endpoint against Python.

[holidays 0.109](https://pypi.org/project/holidays/0.109/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

指定した営業日数だけ日付を進める・戻す。Python原版の `holidays.HolidayBase.get_nth_working_day` に対応します。指定した休日と土日を除外し、−3660〜3660営業日の移動を計算します。正の4桁年に対応します。

ワークスペースのルートで起動

```sh
cargo run --locked -p holidays-working-day
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"date":"2025-05-02","offset":1,"holidays":["2025-05-05"]}' \
  http://127.0.0.1:8188/working-day
```

応答例

```json
"2025-05-06"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `holidays_working_day::working_day` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port holidays-working-day` を付けると単体で検証できます。

[holidays 0.109](https://pypi.org/project/holidays/0.109/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
