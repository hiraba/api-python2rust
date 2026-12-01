# ruptures-l2-cost

[English](#english) · [日本語](#日本語)

## English

Compute a segment's squared-error cost. The reference is `ruptures.costs.CostL2.error`. Computes the sum of squared deviations from each column mean over a nonempty half-open segment.

From the workspace root

```sh
cargo run --locked -p ruptures-l2-cost
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"signal":[[0,1],[1,3],[2,2]],"start":0,"end":3}' \
  http://127.0.0.1:8279/l2-cost
```

Example response

```json
4.0
```

Use `BIND_ADDR` to set the listen address or call `ruptures_l2_cost::l2_cost` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port ruptures-l2-cost` to check this endpoint against Python.

[ruptures 1.1.10](https://pypi.org/project/ruptures/1.1.10/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

区間の二乗誤差コストを計算。Python原版の `ruptures.costs.CostL2.error` に対応します。多変量時系列の半開区間に対して、各列の平均からの二乗偏差を合計します。

ワークスペースのルートで起動

```sh
cargo run --locked -p ruptures-l2-cost
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"signal":[[0,1],[1,3],[2,2]],"start":0,"end":3}' \
  http://127.0.0.1:8279/l2-cost
```

応答例

```json
4.0
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `ruptures_l2_cost::l2_cost` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port ruptures-l2-cost` を付けると単体で検証できます。

[ruptures 1.1.10](https://pypi.org/project/ruptures/1.1.10/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
