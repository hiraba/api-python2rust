# backoff-exponential

[English](#english) · [日本語](#日本語)

## English

Generate capped exponential retry intervals. The reference is `backoff.expo`. Generates the requested number of terms with positive integer base and factor, optional cap and no jitter.

From the workspace root

```sh
cargo run --locked -p backoff-exponential
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"base":2,"factor":3,"cap":20,"count":6}' \
  http://127.0.0.1:8248/exponential
```

Example response

```json
[3,6,12,20,20,20]
```

Use `BIND_ADDR` to set the listen address or call `backoff_exponential::exponential` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port backoff-exponential` to check this endpoint against Python.

[backoff 2.2.1](https://pypi.org/project/backoff/2.2.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

上限付き指数バックオフの待ち時間を生成。Python原版の `backoff.expo` に対応します。正の整数の底・係数と任意の上限を用い、ジッターなしで指定個数の待ち時間を生成します。

ワークスペースのルートで起動

```sh
cargo run --locked -p backoff-exponential
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"base":2,"factor":3,"cap":20,"count":6}' \
  http://127.0.0.1:8248/exponential
```

応答例

```json
[3,6,12,20,20,20]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `backoff_exponential::exponential` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port backoff-exponential` を付けると単体で検証できます。

[backoff 2.2.1](https://pypi.org/project/backoff/2.2.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
