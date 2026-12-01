# pysubs2-srt-time

[English](#english) · [日本語](#日本語)

## English

Format subtitle timestamps for SubRip. The reference is `pysubs2.formats.subrip.SubripFormat.ms_to_timestamp`. Converts nonnegative integer milliseconds through 99:59:59,999 to an SRT timestamp.

From the workspace root

```sh
cargo run --locked -p pysubs2-srt-time
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"milliseconds":3723456}' \
  http://127.0.0.1:8273/srt-time
```

Example response

```json
"01:02:03,456"
```

Use `BIND_ADDR` to set the listen address or call `pysubs2_srt_time::srt_time` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port pysubs2-srt-time` to check this endpoint against Python.

[pysubs2 1.9.1](https://pypi.org/project/pysubs2/1.9.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

SubRipの字幕タイムスタンプを生成。Python原版の `pysubs2.formats.subrip.SubripFormat.ms_to_timestamp` に対応します。0から99時間59分59秒999までのミリ秒をSRT形式で表現します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pysubs2-srt-time
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"milliseconds":3723456}' \
  http://127.0.0.1:8273/srt-time
```

応答例

```json
"01:02:03,456"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pysubs2_srt_time::srt_time` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port pysubs2-srt-time` を付けると単体で検証できます。

[pysubs2 1.9.1](https://pypi.org/project/pysubs2/1.9.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
