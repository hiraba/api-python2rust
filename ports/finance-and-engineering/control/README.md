# control-transfer-response

[English](#english) · [日本語](#日本語)

## English

Evaluate a SISO transfer function. The reference is `control.evalfr`. Evaluates real-coefficient numerator and denominator polynomials in descending powers at a complex point, returning real and imaginary components.

From the workspace root

```sh
cargo run --locked -p control-transfer-response
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"numerator":[1],"denominator":[1,1],"point":[0,1]}' \
  http://127.0.0.1:8413/transfer-response
```

Example response

```json
[0.5,-0.5]
```

Use `BIND_ADDR` to set the listen address or call `control_transfer_response::transfer_response` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port control-transfer-response` to check this endpoint against Python.

[control 0.10.2](https://pypi.org/project/control/0.10.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

伝達関数の複素応答を評価。Python原版の `control.evalfr` に対応します。単入力・単出力系の実係数多項式を降べき順で受け、指定点での実部と虚部を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p control-transfer-response
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"numerator":[1],"denominator":[1,1],"point":[0,1]}' \
  http://127.0.0.1:8413/transfer-response
```

応答例

```json
[0.5,-0.5]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `control_transfer_response::transfer_response` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port control-transfer-response` を付けると単体で検証できます。

[control 0.10.2](https://pypi.org/project/control/0.10.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
