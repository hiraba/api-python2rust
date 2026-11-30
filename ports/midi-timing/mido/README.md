# mido-tick-timing

[English](#english) · [日本語](#日本語)

## English

Convert MIDI delta ticks into elapsed seconds. The reference is `mido.tick2second`. Returns cumulative event times for a fixed PPQN and tempo in microseconds per quarter note. All tick deltas are nonnegative.

From the workspace root

```sh
cargo run --locked -p mido-tick-timing
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"deltas":[0,240,240,480],"ticks_per_beat":480,"tempo":500000}' \
  http://127.0.0.1:8139/event-times
```

Example response

```json
[0.0,0.25,0.5,1.0]
```

Use `BIND_ADDR` to set the listen address or call `mido_tick_timing::event_times` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port mido-tick-timing` to check this endpoint against Python.

[mido 1.3.3](https://pypi.org/project/mido/1.3.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

MIDIのデルタティックを経過秒に変換。Python原版の `mido.tick2second` に対応します。四分音符あたりのティック数とテンポ（マイクロ秒）を固定し、非負のデルタティック列を各イベントの累積秒に変換します。

ワークスペースのルートで起動

```sh
cargo run --locked -p mido-tick-timing
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"deltas":[0,240,240,480],"ticks_per_beat":480,"tempo":500000}' \
  http://127.0.0.1:8139/event-times
```

応答例

```json
[0.0,0.25,0.5,1.0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `mido_tick_timing::event_times` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port mido-tick-timing` を付けると単体で検証できます。

[mido 1.3.3](https://pypi.org/project/mido/1.3.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
