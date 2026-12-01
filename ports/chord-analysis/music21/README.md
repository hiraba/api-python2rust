# music21-interval-vector

[English](#english) · [日本語](#日本語)

## English

Count interval classes in a chord. The reference is `music21.chord.Chord.intervalVector`. Uses MIDI pitches 0–127, merges octave-equivalent pitch classes and returns counts for interval classes one through six.

From the workspace root

```sh
cargo run --locked -p music21-interval-vector
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"pitches":[60,64,67]}' \
  http://127.0.0.1:8225/interval-vector
```

Example response

```json
[0,0,1,1,1,0]
```

Use `BIND_ADDR` to set the listen address or call `music21_interval_vector::interval_vector` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port music21-interval-vector` to check this endpoint against Python.

[music21 10.5.2](https://pypi.org/project/music21/10.5.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

和音に含まれる音程クラスを数える。Python原版の `music21.chord.Chord.intervalVector` に対応します。0〜127のMIDI音高からオクターブ違いを統合し、音程クラス1〜6の出現数を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p music21-interval-vector
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"pitches":[60,64,67]}' \
  http://127.0.0.1:8225/interval-vector
```

応答例

```json
[0,0,1,1,1,0]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `music21_interval_vector::interval_vector` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port music21-interval-vector` を付けると単体で検証できます。

[music21 10.5.2](https://pypi.org/project/music21/10.5.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
