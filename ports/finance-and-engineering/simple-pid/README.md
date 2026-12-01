# simple-pid-controller-outputs

[English](#english) · [日本語](#日本語)

## English

Simulate a PID controller. The reference is `simple_pid.PID`. Uses explicit positive time steps, derivative on measurement, and integral/output clamping.

From the workspace root

```sh
cargo run --locked -p simple-pid-controller-outputs
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"gains":[1,0.25,0.1],"setpoint":3,"limits":[-5,5],"samples":[[0,1],[2,0.5],[4,1]]}' \
  http://127.0.0.1:8409/controller-outputs
```

Example response

```json
[3.75,1.475,-0.575]
```

Use `BIND_ADDR` to set the listen address or call `simple_pid_controller_outputs::controller_outputs` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port simple-pid-controller-outputs` to check this endpoint against Python.

[simple-pid 2.0.1](https://pypi.org/project/simple-pid/2.0.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

PID制御の応答を計算。Python原版の `simple_pid.PID` に対応します。各測定の時間差を指定し、測定値微分と積分・出力の上下限制限を適用します。

ワークスペースのルートで起動

```sh
cargo run --locked -p simple-pid-controller-outputs
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"gains":[1,0.25,0.1],"setpoint":3,"limits":[-5,5],"samples":[[0,1],[2,0.5],[4,1]]}' \
  http://127.0.0.1:8409/controller-outputs
```

応答例

```json
[3.75,1.475,-0.575]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `simple_pid_controller_outputs::controller_outputs` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port simple-pid-controller-outputs` を付けると単体で検証できます。

[simple-pid 2.0.1](https://pypi.org/project/simple-pid/2.0.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
