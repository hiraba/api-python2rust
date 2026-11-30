# celery-backoff

[English](#english) · [日本語](#日本語)

## English

Capped exponential retry delays. The reference is `celery.utils.time.get_exponential_backoff_interval`. Integer delays with nonnegative retry counts and jitter disabled.

From the workspace root

```sh
cargo run --locked -p celery-backoff
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"factor":3,"retries":4,"maximum":30}' \
  http://127.0.0.1:8054/backoff
```

Example response

```json
30
```

Use `BIND_ADDR` to set the listen address or call `celery_backoff::backoff` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port celery-backoff` to check this endpoint against Python.

[celery 5.7.0](https://pypi.org/project/celery/5.7.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

上限付きの指数バックオフ。Python原版の `celery.utils.time.get_exponential_backoff_interval` に対応します。整数の待機時間と非負のリトライ回数を扱い、ジッターは無効です。

ワークスペースのルートで起動

```sh
cargo run --locked -p celery-backoff
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"factor":3,"retries":4,"maximum":30}' \
  http://127.0.0.1:8054/backoff
```

応答例

```json
30
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `celery_backoff::backoff` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port celery-backoff` を付けると単体で検証できます。

[celery 5.7.0](https://pypi.org/project/celery/5.7.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
