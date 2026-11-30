# optuna-median

[English](#english) · [日本語](#日本語)

## English

Apply the median stopping rule to trial histories. The reference is `optuna.pruners.MedianPruner.prune`. Dense finite per-step observations for one objective. Checks every step with zero warmup and the requested completed-trial startup threshold.

From the workspace root

```sh
cargo run --locked -p optuna-median
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"completed":[[2,3],[5,5]],"current":[6,7],"startup":2,"maximize":false}' \
  http://127.0.0.1:8088/should-prune
```

Example response

```json
true
```

Use `BIND_ADDR` to set the listen address or call `optuna_median::should_prune` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port optuna-median` to check this endpoint against Python.

[optuna 5.1.0](https://pypi.org/project/optuna/5.1.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

試行履歴から中央値による早期打ち切りを判定。Python原版の `optuna.pruners.MedianPruner.prune` に対応します。単一の目的関数についてステップごとの連続した有限値を指定します。ウォームアップは0、判定間隔は1で、完了試行数の開始条件を指定できます。

ワークスペースのルートで起動

```sh
cargo run --locked -p optuna-median
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"completed":[[2,3],[5,5]],"current":[6,7],"startup":2,"maximize":false}' \
  http://127.0.0.1:8088/should-prune
```

応答例

```json
true
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `optuna_median::should_prune` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port optuna-median` を付けると単体で検証できます。

[optuna 5.1.0](https://pypi.org/project/optuna/5.1.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
