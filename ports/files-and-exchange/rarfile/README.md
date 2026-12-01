# rarfile-dos-timestamp

[English](#english) · [日本語](#日本語)

## English

Decode DOS archive timestamps. The reference is `rarfile.parse_dos_time`. Extracts six packed fields from an unsigned 32-bit word, preserving even out-of-calendar field values just as the reference decoder does.

From the workspace root

```sh
cargo run --locked -p rarfile-dos-timestamp
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"stamp":1487424047}' \
  http://127.0.0.1:8376/dos-timestamp
```

Example response

```json
[2024,5,8,9,17,30]
```

Use `BIND_ADDR` to set the listen address or call `rarfile_dos_timestamp::dos_timestamp` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port rarfile-dos-timestamp` to check this endpoint against Python.

[rarfile 4.5](https://pypi.org/project/rarfile/4.5/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

DOSアーカイブ時刻を復号。Python原版の `rarfile.parse_dos_time` に対応します。符号なし32ビットから6項目を取り出し、暦の範囲外のフィールド値も原版と同じく保持します。

ワークスペースのルートで起動

```sh
cargo run --locked -p rarfile-dos-timestamp
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"stamp":1487424047}' \
  http://127.0.0.1:8376/dos-timestamp
```

応答例

```json
[2024,5,8,9,17,30]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `rarfile_dos_timestamp::dos_timestamp` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port rarfile-dos-timestamp` を付けると単体で検証できます。

[rarfile 4.5](https://pypi.org/project/rarfile/4.5/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
