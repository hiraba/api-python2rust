# tsfresh-series-features

[English](#english) · [日本語](#日本語)

## English

Compute time-series change and crossing features. The reference is `tsfresh.feature_extraction.feature_calculators`. Returns absolute sum of changes, threshold crossing count and longest run above the mean for a nonempty series.

From the workspace root

```sh
cargo run --locked -p tsfresh-series-features
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"values":[1,2,2,-1,4],"threshold":1}' \
  http://127.0.0.1:8278/series-features
```

Example response

```json
[9.0,3,2]
```

Use `BIND_ADDR` to set the listen address or call `tsfresh_series_features::series_features` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port tsfresh-series-features` to check this endpoint against Python.

[tsfresh 0.21.2](https://pypi.org/project/tsfresh/0.21.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

時系列の変化量と交差回数を算出。Python原版の `tsfresh.feature_extraction.feature_calculators` に対応します。空でない時系列について差の絶対値の和、しきい値の交差回数、平均を上回る最長連続長を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p tsfresh-series-features
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"values":[1,2,2,-1,4],"threshold":1}' \
  http://127.0.0.1:8278/series-features
```

応答例

```json
[9.0,3,2]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `tsfresh_series_features::series_features` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port tsfresh-series-features` を付けると単体で検証できます。

[tsfresh 0.21.2](https://pypi.org/project/tsfresh/0.21.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
