# pendulum-period

[English](#english) · [日本語](#日本語)

## English

Find the first and last date of a calendar period. The reference is `pendulum.Date.first_of and last_of`. Handles month, quarter and year for ISO dates in years 0001–9998. Returns inclusive boundaries.

From the workspace root

```sh
cargo run --locked -p pendulum-period
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"date":"2024-02-29","period":"quarter"}' \
  http://127.0.0.1:8187/period-bounds
```

Example response

```json
["2024-01-01","2024-03-31"]
```

Use `BIND_ADDR` to set the listen address or call `pendulum_period::period_bounds` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port pendulum-period` to check this endpoint against Python.

[pendulum 3.3.0](https://pypi.org/project/pendulum/3.3.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

暦期間の開始日と終了日を求める。Python原版の `pendulum.Date.first_of and last_of` に対応します。0001〜9998年のISO日付について、月・四半期・年の両端の日付を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pendulum-period
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"date":"2024-02-29","period":"quarter"}' \
  http://127.0.0.1:8187/period-bounds
```

応答例

```json
["2024-01-01","2024-03-31"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pendulum_period::period_bounds` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port pendulum-period` を付けると単体で検証できます。

[pendulum 3.3.0](https://pypi.org/project/pendulum/3.3.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
