# icalendar-duration

[English](#english) · [日本語](#日本語)

## English

Encode signed durations for iCalendar. The reference is `icalendar.vDuration.to_ical`. Encodes whole seconds with day, hour, minute and second components. Supports the range of Python timedelta with whole seconds.

From the workspace root

```sh
cargo run --locked -p icalendar-duration
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"seconds":-90061}' \
  http://127.0.0.1:8130/duration
```

Example response

```json
"-P1DT1H1M1S"
```

Use `BIND_ADDR` to set the listen address or call `icalendar_duration::duration` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port icalendar-duration` to check this endpoint against Python.

[icalendar 7.3.2](https://pypi.org/project/icalendar/7.3.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

符号付き期間をiCalendar形式に変換。Python原版の `icalendar.vDuration.to_ical` に対応します。秒単位の期間を日・時・分・秒に分解します。Pythonのtimedeltaで表現可能な整数秒に対応します。

ワークスペースのルートで起動

```sh
cargo run --locked -p icalendar-duration
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"seconds":-90061}' \
  http://127.0.0.1:8130/duration
```

応答例

```json
"-P1DT1H1M1S"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `icalendar_duration::duration` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port icalendar-duration` を付けると単体で検証できます。

[icalendar 7.3.2](https://pypi.org/project/icalendar/7.3.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
