# midiutil-tuning-bytes

[English](#english) · [日本語](#日本語)

## English

Encode MIDI tuning frequencies. The reference is `midiutil.MidiFile.frequencyTransform`. Returns the MIDI note and 14-bit fractional semitone for frequencies within MIDI notes 0 to 127.

From the workspace root

```sh
cargo run --locked -p midiutil-tuning-bytes
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"frequency":450}' \
  http://127.0.0.1:8291/tuning-bytes
```

Example response

```json
[69,49,102]
```

Use `BIND_ADDR` to set the listen address or call `midiutil_tuning_bytes::tuning_bytes` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port midiutil-tuning-bytes` to check this endpoint against Python.

[MIDIUtil 1.2.1](https://pypi.org/project/MIDIUtil/1.2.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

周波数をMIDIチューニングの3バイト値に変換。Python原版の `midiutil.MidiFile.frequencyTransform` に対応します。MIDIノート0以上128未満に相当する周波数を、ノート番号と14ビットの半音小数部に変換します。

ワークスペースのルートで起動

```sh
cargo run --locked -p midiutil-tuning-bytes
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"frequency":450}' \
  http://127.0.0.1:8291/tuning-bytes
```

応答例

```json
[69,49,102]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `midiutil_tuning_bytes::tuning_bytes` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port midiutil-tuning-bytes` を付けると単体で検証できます。

[MIDIUtil 1.2.1](https://pypi.org/project/MIDIUtil/1.2.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
