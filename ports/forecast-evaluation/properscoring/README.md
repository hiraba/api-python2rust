# properscoring-ensemble-crps

[English](#english) · [日本語](#日本語)

## English

Score an ensemble forecast with CRPS. The reference is `properscoring.crps_ensemble`. Computes the unweighted continuous ranked probability score for a scalar observation and nonempty ensemble.

From the workspace root

```sh
cargo run --locked -p properscoring-ensemble-crps
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"observation":2,"forecasts":[4,1,3]}' \
  http://127.0.0.1:8281/ensemble-crps
```

Example response

```json
0.6666666666666667
```

Use `BIND_ADDR` to set the listen address or call `properscoring_ensemble_crps::ensemble_crps` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port properscoring-ensemble-crps` to check this endpoint against Python.

[properscoring 0.1](https://pypi.org/project/properscoring/0.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

アンサンブル予測のCRPSを算出。Python原版の `properscoring.crps_ensemble` に対応します。1つの観測値と空でない予測集合に対し、等重みの連続順位確率スコアを返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p properscoring-ensemble-crps
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"observation":2,"forecasts":[4,1,3]}' \
  http://127.0.0.1:8281/ensemble-crps
```

応答例

```json
0.6666666666666667
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `properscoring_ensemble_crps::ensemble_crps` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port properscoring-ensemble-crps` を付けると単体で検証できます。

[properscoring 0.1](https://pypi.org/project/properscoring/0.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
