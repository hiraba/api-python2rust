# limits-rate-spec

[English](#english) · [日本語](#日本語)

## English

Parse textual rate limits and their durations. The reference is `limits.util.parse_many`. Accepts one or more positive quotas using / or per and second, minute, hour or day units, separated by semicolons.

From the workspace root

```sh
cargo run --locked -p limits-rate-spec
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"limits":"2/minute; 3 per 2 hours"}' \
  http://127.0.0.1:8247/rate-spec
```

Example response

```json
[[2,1,"minute",60],[3,2,"hour",7200]]
```

Use `BIND_ADDR` to set the listen address or call `limits_rate_spec::rate_spec` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port limits-rate-spec` to check this endpoint against Python.

[limits 5.8.0](https://pypi.org/project/limits/5.8.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

文字列のレート制限と期間を解析。Python原版の `limits.util.parse_many` に対応します。正の回数と秒・分・時・日の単位を/またはperで結び、セミコロンで複数の設定を指定できます。

ワークスペースのルートで起動

```sh
cargo run --locked -p limits-rate-spec
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"limits":"2/minute; 3 per 2 hours"}' \
  http://127.0.0.1:8247/rate-spec
```

応答例

```json
[[2,1,"minute",60],[3,2,"hour",7200]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `limits_rate_spec::rate_spec` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port limits-rate-spec` を付けると単体で検証できます。

[limits 5.8.0](https://pypi.org/project/limits/5.8.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
