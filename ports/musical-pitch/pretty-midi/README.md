# pretty-midi-pitch

[English](#english) · [日本語](#日本語)

## English

Convert MIDI pitches to names and frequencies. The reference is `pretty_midi.note_number_to_name and note_number_to_hz`. Maps integer MIDI notes from 0 to 127 to sharp-based names and equal-tempered frequencies in hertz at A4 = 440 Hz.

From the workspace root

```sh
cargo run --locked -p pretty-midi-pitch
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"note":69}' \
  http://127.0.0.1:8194/pitch
```

Example response

```json
["A4",440.0]
```

Use `BIND_ADDR` to set the listen address or call `pretty_midi_pitch::pitch` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port pretty-midi-pitch` to check this endpoint against Python.

[pretty-midi 0.2.11.post0](https://pypi.org/project/pretty-midi/0.2.11.post0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

MIDI音高を音名と周波数に変換。Python原版の `pretty_midi.note_number_to_name and note_number_to_hz` に対応します。0〜127のMIDIノート番号をシャープ表記の音名と、A4を440 Hzとする平均律の周波数へ変換します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pretty-midi-pitch
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"note":69}' \
  http://127.0.0.1:8194/pitch
```

応答例

```json
["A4",440.0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pretty_midi_pitch::pitch` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port pretty-midi-pitch` を付けると単体で検証できます。

[pretty-midi 0.2.11.post0](https://pypi.org/project/pretty-midi/0.2.11.post0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
