# uncertainties-linear

[English](#english) · [日本語](#日本語)

## English

Propagate uncertainty through a linear combination. The reference is `uncertainties.ufloat, nominal_value and std_dev`. Uses independent input variables and (index, coefficient) terms. Repeated indices share a variable, so correlated terms can cancel.

From the workspace root

```sh
cargo run --locked -p uncertainties-linear
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"variables":[[2,3],[4,4]],"terms":[[0,1],[1,1]],"offset":0}' \
  http://127.0.0.1:8197/linear-combination
```

Example response

```json
[6.0,5.0]
```

Use `BIND_ADDR` to set the listen address or call `uncertainties_linear::linear_combination` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port uncertainties-linear` to check this endpoint against Python.

[uncertainties 3.2.3](https://pypi.org/project/uncertainties/3.2.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

線形結合で不確かさを伝播させる。Python原版の `uncertainties.ufloat, nominal_value and std_dev` に対応します。独立した入力値と標準偏差に、インデックス・係数で指定した項を適用します。同じ変数を参照する項は相関を考慮して合算します。

ワークスペースのルートで起動

```sh
cargo run --locked -p uncertainties-linear
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"variables":[[2,3],[4,4]],"terms":[[0,1],[1,1]],"offset":0}' \
  http://127.0.0.1:8197/linear-combination
```

応答例

```json
[6.0,5.0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `uncertainties_linear::linear_combination` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port uncertainties-linear` を付けると単体で検証できます。

[uncertainties 3.2.3](https://pypi.org/project/uncertainties/3.2.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
