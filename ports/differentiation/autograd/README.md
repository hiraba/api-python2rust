# autograd-polynomial-gradient

[English](#english) · [日本語](#日本語)

## English

Evaluate a polynomial derivative. The reference is `autograd.grad`. Evaluates the derivative from ascending-power coefficients at each supplied point using Horner's method.

From the workspace root

```sh
cargo run --locked -p autograd-polynomial-gradient
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"coefficients":[2,-3,0,4],"points":[-1,0,2]}' \
  http://127.0.0.1:8276/polynomial-gradient
```

Example response

```json
[9.0,-3.0,45.0]
```

Use `BIND_ADDR` to set the listen address or call `autograd_polynomial_gradient::polynomial_gradient` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port autograd-polynomial-gradient` to check this endpoint against Python.

[autograd 1.9.1](https://pypi.org/project/autograd/1.9.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

多項式の導関数を評価。Python原版の `autograd.grad` に対応します。昇べき順の係数を指定し、各点で導関数をホーナー法により評価します。

ワークスペースのルートで起動

```sh
cargo run --locked -p autograd-polynomial-gradient
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"coefficients":[2,-3,0,4],"points":[-1,0,2]}' \
  http://127.0.0.1:8276/polynomial-gradient
```

応答例

```json
[9.0,-3.0,45.0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `autograd_polynomial_gradient::polynomial_gradient` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port autograd-polynomial-gradient` を付けると単体で検証できます。

[autograd 1.9.1](https://pypi.org/project/autograd/1.9.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
