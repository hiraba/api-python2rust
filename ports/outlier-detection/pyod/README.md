# pyod-mad-scores

[English](#english) · [日本語](#日本語)

## English

Score outliers with median absolute deviation. The reference is `pyod.models.mad.MAD.fit`. Returns PyOD's univariate modified Z-scores, including its zero-deviation convention.

From the workspace root

```sh
cargo run --locked -p pyod-mad-scores
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"values":[1,2,3,7,25]}' \
  http://127.0.0.1:8282/mad-scores
```

Example response

```json
[0.6745,0.33725,0.0,1.349,7.4195]
```

Use `BIND_ADDR` to set the listen address or call `pyod_mad_scores::mad_scores` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port pyod-mad-scores` to check this endpoint against Python.

[pyod 3.6.9](https://pypi.org/project/pyod/3.6.9/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

中央絶対偏差による外れ値スコアを算出。Python原版の `pyod.models.mad.MAD.fit` に対応します。1変量の修正Zスコアを返し、中央絶対偏差がゼロの場合も原版の規約に従います。

ワークスペースのルートで起動

```sh
cargo run --locked -p pyod-mad-scores
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"values":[1,2,3,7,25]}' \
  http://127.0.0.1:8282/mad-scores
```

応答例

```json
[0.6745,0.33725,0.0,1.349,7.4195]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pyod_mad_scores::mad_scores` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port pyod-mad-scores` を付けると単体で検証できます。

[pyod 3.6.9](https://pypi.org/project/pyod/3.6.9/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
