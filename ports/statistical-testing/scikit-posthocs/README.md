# posthocs-significance-table

[English](#english) · [日本語](#日本語)

## English

Format a matrix of pairwise p-values. The reference is `scikit_posthocs.sign_table`. Accepts square matrices of probabilities and independently selects the upper or lower triangle. The exact 0.05 boundary retains its numeric label.

From the workspace root

```sh
cargo run --locked -p posthocs-significance-table
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"matrix":[[1,0.001,0.05],[0.001,1,0.8],[0.05,0.8,1]],"lower":true,"upper":true}' \
  http://127.0.0.1:8280/significance-table
```

Example response

```json
[["-","**","0.05"],["**","-","NS"],["0.05","NS","-"]]
```

Use `BIND_ADDR` to set the listen address or call `posthocs_significance_table::significance_table` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port posthocs-significance-table` to check this endpoint against Python.

[scikit-posthocs 0.18.0](https://pypi.org/project/scikit-posthocs/0.18.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

ペア比較のp値行列を有意記号に変換。Python原版の `scikit_posthocs.sign_table` に対応します。正方行列の上・下三角を選択できます。原版と同様に0.05は数値の表記を保持します。

ワークスペースのルートで起動

```sh
cargo run --locked -p posthocs-significance-table
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"matrix":[[1,0.001,0.05],[0.001,1,0.8],[0.05,0.8,1]],"lower":true,"upper":true}' \
  http://127.0.0.1:8280/significance-table
```

応答例

```json
[["-","**","0.05"],["**","-","NS"],["0.05","NS","-"]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `posthocs_significance_table::significance_table` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port posthocs-significance-table` を付けると単体で検証できます。

[scikit-posthocs 0.18.0](https://pypi.org/project/scikit-posthocs/0.18.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
