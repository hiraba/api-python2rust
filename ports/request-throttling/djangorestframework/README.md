# drf-throttle-rate

[English](#english) · [日本語](#日本語)

## English

Parse request quotas and throttle periods. The reference is `SimpleRateThrottle.parse_rate`. Parses a signed decimal i64 quota and the first character of the unit (s, m, h or d). A null rate yields two nulls.

From the workspace root

```sh
cargo run --locked -p drf-throttle-rate
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"rate":"120/hour"}' \
  http://127.0.0.1:8125/parse-rate
```

Example response

```json
[120,3600]
```

Use `BIND_ADDR` to set the listen address or call `drf_throttle_rate::parse_rate` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port drf-throttle-rate` to check this endpoint against Python.

[djangorestframework 3.18.3](https://pypi.org/project/djangorestframework/3.18.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

リクエスト上限と期間をレート表記から取得。Python原版の `SimpleRateThrottle.parse_rate` に対応します。符号付き64ビット整数の回数と、単位の先頭文字s・m・h・dを読み取ります。nullは2つのnullを返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p drf-throttle-rate
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"rate":"120/hour"}' \
  http://127.0.0.1:8125/parse-rate
```

応答例

```json
[120,3600]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `drf_throttle_rate::parse_rate` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port drf-throttle-rate` を付けると単体で検証できます。

[djangorestframework 3.18.3](https://pypi.org/project/djangorestframework/3.18.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
