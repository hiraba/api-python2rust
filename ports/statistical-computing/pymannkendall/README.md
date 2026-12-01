# pymannkendall-trend-score

[English](#english) · [日本語](#日本語)

## English

Calculate the original Mann–Kendall score and tau. The reference is `pymannkendall.original_test`. Handles ties with the original test's pair denominator. Accepts 2 to 4096 observations.

From the workspace root

```sh
cargo run --locked -p pymannkendall-trend-score
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"series":[1,3,2,4,4]}' \
  http://127.0.0.1:8335/trend-score
```

Example response

```json
[7.0,0.7]
```

Use `BIND_ADDR` to set the listen address or call `pymannkendall_trend_score::trend_score` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port pymannkendall-trend-score` to check this endpoint against Python.

[pymannkendall 1.4.3](https://pypi.org/project/pymannkendall/1.4.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Mann–Kendall検定のスコアとτを算出。Python原版の `pymannkendall.original_test` に対応します。同順位を考慮し、2〜4096件の系列を元の検定の分母で評価します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pymannkendall-trend-score
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"series":[1,3,2,4,4]}' \
  http://127.0.0.1:8335/trend-score
```

応答例

```json
[7.0,0.7]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pymannkendall_trend_score::trend_score` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port pymannkendall-trend-score` を付けると単体で検証できます。

[pymannkendall 1.4.3](https://pypi.org/project/pymannkendall/1.4.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
