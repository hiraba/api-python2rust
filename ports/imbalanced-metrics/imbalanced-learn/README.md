# imblearn-gmean

[English](#english) · [日本語](#日本語)

## English

Calculate the binary geometric mean of sensitivity and specificity. The reference is `imblearn.metrics.geometric_mean_score`. Uses binary labels 0 and 1 with average=binary. A missing class contributes zero recall.

From the workspace root

```sh
cargo run --locked -p imblearn-gmean
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"truth":[0,0,1,1],"prediction":[0,0,1,0]}' \
  http://127.0.0.1:8087/gmean
```

Example response

```json
0.7071067811865476
```

Use `BIND_ADDR` to set the listen address or call `imblearn_gmean::gmean` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port imblearn-gmean` to check this endpoint against Python.

[imbalanced-learn 0.14.2](https://pypi.org/project/imbalanced-learn/0.14.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

二値分類の感度と特異度の幾何平均。Python原版の `imblearn.metrics.geometric_mean_score` に対応します。ラベル0と1を対象にaverage=binaryで計算します。出現しないクラスの再現率は0として扱います。

ワークスペースのルートで起動

```sh
cargo run --locked -p imblearn-gmean
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"truth":[0,0,1,1],"prediction":[0,0,1,0]}' \
  http://127.0.0.1:8087/gmean
```

応答例

```json
0.7071067811865476
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `imblearn_gmean::gmean` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port imblearn-gmean` を付けると単体で検証できます。

[imbalanced-learn 0.14.2](https://pypi.org/project/imbalanced-learn/0.14.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
