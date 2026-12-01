# soundfile-pcm16-bytes

[English](#english) · [日本語](#日本語)

## English

Encode interleaved signed PCM16 audio. The reference is `soundfile.write`. Encodes equal-width nonempty channel frames as headerless little-endian PCM16 data.

From the workspace root

```sh
cargo run --locked -p soundfile-pcm16-bytes
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"frames":[[0,32767],[-32768,-1]]}' \
  http://127.0.0.1:8292/pcm16-bytes
```

Example response

```json
[0,0,255,127,0,128,255,255]
```

Use `BIND_ADDR` to set the listen address or call `soundfile_pcm16_bytes::pcm16_bytes` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port soundfile-pcm16-bytes` to check this endpoint against Python.

[soundfile 0.14.0](https://pypi.org/project/soundfile/0.14.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

インターリーブ形式の符号付きPCM16音声を生成。Python原版の `soundfile.write` に対応します。各フレームのチャネル数が等しい整数音声を、ヘッダーなしのリトルエンディアンPCM16に変換します。

ワークスペースのルートで起動

```sh
cargo run --locked -p soundfile-pcm16-bytes
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"frames":[[0,32767],[-32768,-1]]}' \
  http://127.0.0.1:8292/pcm16-bytes
```

応答例

```json
[0,0,255,127,0,128,255,255]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `soundfile_pcm16_bytes::pcm16_bytes` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port soundfile-pcm16-bytes` を付けると単体で検証できます。

[soundfile 0.14.0](https://pypi.org/project/soundfile/0.14.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
