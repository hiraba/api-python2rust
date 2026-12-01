# filterpy-kalman

[English](#english) · [日本語](#日本語)

## English

Filter scalar measurements with a Kalman model. The reference is `filterpy.kalman.predict and update`. Returns posterior mean and variance after each measurement with identity transition and observation matrices, constant process variance and positive observation variance.

From the workspace root

```sh
cargo run --locked -p filterpy-kalman
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"mean":0,"variance":1,"process":0,"noise":1,"measurements":[2]}' \
  http://127.0.0.1:8227/filter-series
```

Example response

```json
[[1.0,0.5]]
```

Use `BIND_ADDR` to set the listen address or call `filterpy_kalman::filter_series` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port filterpy-kalman` to check this endpoint against Python.

[filterpy 2.0.0](https://pypi.org/project/filterpy/2.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

1変数のカルマンモデルで観測値を更新。Python原版の `filterpy.kalman.predict and update` に対応します。状態遷移と観測係数を1に固定し、指定したプロセス分散と正の観測分散から各ステップの事後平均・分散を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p filterpy-kalman
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"mean":0,"variance":1,"process":0,"noise":1,"measurements":[2]}' \
  http://127.0.0.1:8227/filter-series
```

応答例

```json
[[1.0,0.5]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `filterpy_kalman::filter_series` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port filterpy-kalman` を付けると単体で検証できます。

[filterpy 2.0.0](https://pypi.org/project/filterpy/2.0.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
