# arrow-span

[English](#english) · [日本語](#日本語)

## English

Find the first and last dates of a calendar period. The reference is `arrow.Arrow.span`. UTC dates in years 0001–9998. Returns inclusive calendar dates for a week (Monday start), month, quarter or year.

From the workspace root

```sh
cargo run --locked -p arrow-span
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"date":"2024-02-29","frame":"quarter"}' \
  http://127.0.0.1:8078/span
```

Example response

```json
["2024-01-01","2024-03-31"]
```

Use `BIND_ADDR` to set the listen address or call `arrow_span::span` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port arrow-span` to check this endpoint against Python.

[arrow 1.4.0](https://pypi.org/project/arrow/1.4.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

暦期間の初日と末日を算出。Python原版の `arrow.Arrow.span` に対応します。0001～9998年のUTC日付を対象に、月曜始まりの週・月・四半期・年の初日と末日を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p arrow-span
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"date":"2024-02-29","frame":"quarter"}' \
  http://127.0.0.1:8078/span
```

応答例

```json
["2024-01-01","2024-03-31"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `arrow_span::span` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port arrow-span` を付けると単体で検証できます。

[arrow 1.4.0](https://pypi.org/project/arrow/1.4.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
