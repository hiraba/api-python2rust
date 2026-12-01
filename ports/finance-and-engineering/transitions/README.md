# transitions-state-trace

[English](#english) · [日本語](#日本語)

## English

Run a named finite-state machine. The reference is `transitions.Machine`. Replays deterministic (trigger, source, destination) transitions and includes the initial state in its trace.

From the workspace root

```sh
cargo run --locked -p transitions-state-trace
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"states":["idle","running"],"initial":"idle","rules":[["start","idle","running"],["stop","running","idle"]],"events":["start","stop"]}' \
  http://127.0.0.1:8410/state-trace
```

Example response

```json
["idle","running","idle"]
```

Use `BIND_ADDR` to set the listen address or call `transitions_state_trace::state_trace` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port transitions-state-trace` to check this endpoint against Python.

[transitions 0.9.3](https://pypi.org/project/transitions/0.9.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

有限状態機械の遷移を再生。Python原版の `transitions.Machine` に対応します。イベント・元状態・先状態を定義し、初期状態からの履歴を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p transitions-state-trace
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"states":["idle","running"],"initial":"idle","rules":[["start","idle","running"],["stop","running","idle"]],"events":["start","stop"]}' \
  http://127.0.0.1:8410/state-trace
```

応答例

```json
["idle","running","idle"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `transitions_state_trace::state_trace` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port transitions-state-trace` を付けると単体で検証できます。

[transitions 0.9.3](https://pypi.org/project/transitions/0.9.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
