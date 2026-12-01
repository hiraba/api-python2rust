# webvtt-py-cue-text

[English](#english) · [日本語](#日本語)

## English

Read plain WebVTT cues. The reference is `webvtt.from_string`. Reads a WEBVTT header and timestamped cues with an optional identifier and multiline plain text. Timestamps use HH:MM:SS.mmm.

From the workspace root

```sh
cargo run --locked -p webvtt-py-cue-text
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"source":"WEBVTT\n\nintro\n00:00:01.250 --> 00:00:03.000\nHello\nworld\n"}' \
  http://127.0.0.1:8352/cue-text
```

Example response

```json
[["intro","00:00:01.250","00:00:03.000","Hello\nworld"]]
```

Use `BIND_ADDR` to set the listen address or call `webvtt_py_cue_text::cue_text` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port webvtt-py-cue-text` to check this endpoint against Python.

[webvtt-py 0.8.0](https://pypi.org/project/webvtt-py/0.8.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

WebVTT字幕キューを読む。Python原版の `webvtt.from_string` に対応します。WEBVTTヘッダー、識別子、時刻、複数行のプレーンテキストに対応します。時刻はHH:MM:SS.mmm形式です。

ワークスペースのルートで起動

```sh
cargo run --locked -p webvtt-py-cue-text
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"source":"WEBVTT\n\nintro\n00:00:01.250 --> 00:00:03.000\nHello\nworld\n"}' \
  http://127.0.0.1:8352/cue-text
```

応答例

```json
[["intro","00:00:01.250","00:00:03.000","Hello\nworld"]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `webvtt_py_cue_text::cue_text` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port webvtt-py-cue-text` を付けると単体で検証できます。

[webvtt-py 0.8.0](https://pypi.org/project/webvtt-py/0.8.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
