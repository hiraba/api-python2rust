# tslearn-dtw

[English](#english) · [日本語](#日本語)

## English

Align scalar time series with dynamic time warping. The reference is `tslearn.metrics.dtw`. Computes the unconstrained square-root sum of squared alignment costs for nonempty univariate sequences with up to 2048 samples each.

From the workspace root

```sh
cargo run --locked -p tslearn-dtw
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"first":[1,2,3],"second":[1,2,2,4]}' \
  http://127.0.0.1:8229/dtw-distance
```

Example response

```json
1.0
```

Use `BIND_ADDR` to set the listen address or call `tslearn_dtw::dtw_distance` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port tslearn-dtw` to check this endpoint against Python.

[tslearn 0.10.0](https://pypi.org/project/tslearn/0.10.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

動的時間伸縮法で時系列間の距離を計算。Python原版の `tslearn.metrics.dtw` に対応します。各2048点までの非空の1変量系列について、経路制約のない二乗誤差和の平方根を求めます。

ワークスペースのルートで起動

```sh
cargo run --locked -p tslearn-dtw
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"first":[1,2,3],"second":[1,2,2,4]}' \
  http://127.0.0.1:8229/dtw-distance
```

応答例

```json
1.0
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `tslearn_dtw::dtw_distance` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port tslearn-dtw` を付けると単体で検証できます。

[tslearn 0.10.0](https://pypi.org/project/tslearn/0.10.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
