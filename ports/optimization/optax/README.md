# optax-adam-updates

[English](#english) · [日本語](#日本語)

## English

Compute a sequence of scalar Adam updates. The reference is `optax.adam`. Uses beta1=0.9, beta2=0.999, epsilon=1e-8 and bias correction with the specified learning rate.

From the workspace root

```sh
cargo run --locked -p optax-adam-updates
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"gradients":[2,0,-1],"learning_rate":0.01}' \
  http://127.0.0.1:8275/adam-updates
```

Example response

```json
[-0.009999999950000001,-0.006700582493973258,-0.001772671967098127]
```

Use `BIND_ADDR` to set the listen address or call `optax_adam_updates::adam_updates` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port optax-adam-updates` to check this endpoint against Python.

[optax 0.2.9](https://pypi.org/project/optax/0.2.9/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Adamのスカラー更新量を順に計算。Python原版の `optax.adam` に対応します。学習率を指定し、標準の減衰率・イプシロン・バイアス補正で各更新量を求めます。

ワークスペースのルートで起動

```sh
cargo run --locked -p optax-adam-updates
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"gradients":[2,0,-1],"learning_rate":0.01}' \
  http://127.0.0.1:8275/adam-updates
```

応答例

```json
[-0.009999999950000001,-0.006700582493973258,-0.001772671967098127]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `optax_adam_updates::adam_updates` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port optax-adam-updates` を付けると単体で検証できます。

[optax 0.2.9](https://pypi.org/project/optax/0.2.9/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
