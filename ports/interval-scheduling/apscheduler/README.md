# apscheduler-interval

[English](#english) · [日本語](#日本語)

## English

Compute the next interval trigger time. The reference is `apscheduler.triggers.interval.IntervalTrigger.get_next_fire_time`. Uses whole UTC Unix seconds between 1970 and 2099 with a positive interval, optional previous fire time and inclusive end. Jitter is disabled.

From the workspace root

```sh
cargo run --locked -p apscheduler-interval
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"start":100,"now":135,"interval":10}' \
  http://127.0.0.1:8204/next-fire
```

Example response

```json
140
```

Use `BIND_ADDR` to set the listen address or call `apscheduler_interval::next_fire` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port apscheduler-interval` to check this endpoint against Python.

[APScheduler 3.11.3](https://pypi.org/project/APScheduler/3.11.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

等間隔トリガーの次回実行時刻を計算。Python原版の `apscheduler.triggers.interval.IntervalTrigger.get_next_fire_time` に対応します。1970〜2099年のUTCのUnix秒に対応し、正の間隔、前回の実行時刻、終了時刻を指定できます。ジッターは無効です。

ワークスペースのルートで起動

```sh
cargo run --locked -p apscheduler-interval
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"start":100,"now":135,"interval":10}' \
  http://127.0.0.1:8204/next-fire
```

応答例

```json
140
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `apscheduler_interval::next_fire` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port apscheduler-interval` を付けると単体で検証できます。

[APScheduler 3.11.3](https://pypi.org/project/APScheduler/3.11.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
