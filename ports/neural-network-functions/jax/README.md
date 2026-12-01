# jax-log-softmax

[English](#english) · [日本語](#日本語)

## English

Compute stable log-softmax scores. The reference is `jax.nn.log_softmax`. Normalizes one nonempty vector of finite logits in double precision.

From the workspace root

```sh
cargo run --locked -p jax-log-softmax
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"logits":[1,2,3]}' \
  http://127.0.0.1:8274/log-softmax
```

Example response

```json
[-2.40760596444438,-1.4076059644443801,-0.40760596444438024]
```

Use `BIND_ADDR` to set the listen address or call `jax_log_softmax::log_softmax` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port jax-log-softmax` to check this endpoint against Python.

[jax 0.12.1](https://pypi.org/project/jax/0.12.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

安定した対数ソフトマックスを計算。Python原版の `jax.nn.log_softmax` に対応します。空でない有限値のベクトルを倍精度で正規化します。

ワークスペースのルートで起動

```sh
cargo run --locked -p jax-log-softmax
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"logits":[1,2,3]}' \
  http://127.0.0.1:8274/log-softmax
```

応答例

```json
[-2.40760596444438,-1.4076059644443801,-0.40760596444438024]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `jax_log_softmax::log_softmax` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port jax-log-softmax` を付けると単体で検証できます。

[jax 0.12.1](https://pypi.org/project/jax/0.12.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
