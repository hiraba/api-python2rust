# srt-subtitle-file

[English](#english) · [日本語](#日本語)

## English

Compose SRT subtitle files. The reference is `srt.compose`. Preserves the supplied index and sequence, supports nonnegative millisecond times below 100 hours and plain multiline captions.

From the workspace root

```sh
cargo run --locked -p srt-subtitle-file
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"cues":[[1,1250,3050,"hello\nworld"]]}' \
  http://127.0.0.1:8382/subtitle-file
```

Example response

```json
"1\n00:00:01,250 --> 00:00:03,050\nhello\nworld\n\n"
```

Use `BIND_ADDR` to set the listen address or call `srt_subtitle_file::subtitle_file` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port srt-subtitle-file` to check this endpoint against Python.

[srt 3.5.3](https://pypi.org/project/srt/3.5.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

SRT字幕ファイルを生成。Python原版の `srt.compose` に対応します。入力順と字幕番号を保持し、100時間未満のミリ秒時刻と複数行字幕に対応します。

ワークスペースのルートで起動

```sh
cargo run --locked -p srt-subtitle-file
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"cues":[[1,1250,3050,"hello\nworld"]]}' \
  http://127.0.0.1:8382/subtitle-file
```

応答例

```json
"1\n00:00:01,250 --> 00:00:03,050\nhello\nworld\n\n"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `srt_subtitle_file::subtitle_file` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port srt-subtitle-file` を付けると単体で検証できます。

[srt 3.5.3](https://pypi.org/project/srt/3.5.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
