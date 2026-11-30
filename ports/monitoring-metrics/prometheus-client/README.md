# prometheus-histogram

[English](#english) · [日本語](#日本語)

## English

Accumulate cumulative histogram bucket counts. The reference is `prometheus_client.Histogram.observe`. Supply strictly increasing finite upper bounds. Counts include the implicit +Inf bucket as the final element. Observations are finite JSON numbers.

From the workspace root

```sh
cargo run --locked -p prometheus-histogram
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"bounds":[1,5],"observations":[0,1,2,8]}' \
  http://127.0.0.1:8057/bucket-counts
```

Example response

```json
[2,3,4]
```

Use `BIND_ADDR` to set the listen address or call `prometheus_histogram::bucket_counts` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port prometheus-histogram` to check this endpoint against Python.

[prometheus-client 0.26.0](https://pypi.org/project/prometheus-client/0.26.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

ヒストグラムの累積度数。Python原版の `prometheus_client.Histogram.observe` に対応します。有限の上限値を昇順で指定します。最後の要素は暗黙の +Inf バケットで、観測値には有限の数値を指定します。

ワークスペースのルートで起動

```sh
cargo run --locked -p prometheus-histogram
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"bounds":[1,5],"observations":[0,1,2,8]}' \
  http://127.0.0.1:8057/bucket-counts
```

応答例

```json
[2,3,4]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `prometheus_histogram::bucket_counts` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port prometheus-histogram` を付けると単体で検証できます。

[prometheus-client 0.26.0](https://pypi.org/project/prometheus-client/0.26.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
