# pytz-local-clock

[English](#english) · [日本語](#日本語)

## English

Convert a UTC instant to a local clock and offset. The reference is `pytz.timezone with datetime.astimezone`. Uses UTC Unix seconds in 2000–2037 for UTC, Asia/Tokyo, America/New_York, Europe/London and Australia/Sydney. Returns local ISO time with offset across daylight-saving transitions.

From the workspace root

```sh
cargo run --locked -p pytz-local-clock
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"unix_seconds":1710054000,"zone":"America/New_York"}' \
  http://127.0.0.1:8133/local-time
```

Example response

```json
"2024-03-10T03:00:00-04:00"
```

Use `BIND_ADDR` to set the listen address or call `pytz_local_clock::local_time` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port pytz-local-clock` to check this endpoint against Python.

[pytz 2026.6](https://pypi.org/project/pytz/2026.6/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

UTC時刻から現地時刻とオフセットを取得。Python原版の `pytz.timezone with datetime.astimezone` に対応します。2000～2037年のUTC Unix秒を、UTC・東京・ニューヨーク・ロンドン・シドニーのいずれかの現地ISO時刻に変換し、夏時間を含むオフセットも返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pytz-local-clock
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"unix_seconds":1710054000,"zone":"America/New_York"}' \
  http://127.0.0.1:8133/local-time
```

応答例

```json
"2024-03-10T03:00:00-04:00"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pytz_local_clock::local_time` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port pytz-local-clock` を付けると単体で検証できます。

[pytz 2026.6](https://pypi.org/project/pytz/2026.6/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
