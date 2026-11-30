# pydub-silence

[English](#english) · [日本語](#日本語)

## English

Detect silent intervals in PCM audio. The reference is `pydub.silence.detect_silence`. Accepts signed 16-bit mono PCM at an integer number of samples per millisecond, with a whole-millisecond duration. Window and step are positive milliseconds; threshold is in dBFS.

From the workspace root

```sh
cargo run --locked -p pydub-silence
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"samples":[0,0,0,16000,16000,0,0],"rate":1000,"window":2,"step":1,"dbfs":-40}' \
  http://127.0.0.1:8110/detect
```

Example response

```json
[[0,3],[5,7]]
```

Use `BIND_ADDR` to set the listen address or call `pydub_silence::detect` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port pydub-silence` to check this endpoint against Python.

[pydub 0.25.1](https://pypi.org/project/pydub/0.25.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

PCM音声の無音区間を検出。Python原版の `pydub.silence.detect_silence` に対応します。16ビット符号付きモノラルPCMを扱います。1ミリ秒あたりのサンプル数と全体のミリ秒数は整数です。窓長とステップは正のミリ秒、しきい値はdBFSです。

ワークスペースのルートで起動

```sh
cargo run --locked -p pydub-silence
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"samples":[0,0,0,16000,16000,0,0],"rate":1000,"window":2,"step":1,"dbfs":-40}' \
  http://127.0.0.1:8110/detect
```

応答例

```json
[[0,3],[5,7]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pydub_silence::detect` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port pydub-silence` を付けると単体で検証できます。

[pydub 0.25.1](https://pypi.org/project/pydub/0.25.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
