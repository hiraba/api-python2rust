# humanfriendly-bytes

[English](#english) · [日本語](#日本語)

## English

Parse decimal and binary storage sizes. The reference is `humanfriendly.parse_size`. Accepts nonnegative decimal numbers and abbreviated B, KB–PB or KiB–PiB units case-insensitively. The binary flag selects the base for ambiguous units. Results are limited to 2^53 bytes.

From the workspace root

```sh
cargo run --locked -p humanfriendly-bytes
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"size":"1.5 MiB","binary":false}' \
  http://127.0.0.1:8189/parse-bytes
```

Example response

```json
1572864
```

Use `BIND_ADDR` to set the listen address or call `humanfriendly_bytes::parse_bytes` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port humanfriendly-bytes` to check this endpoint against Python.

[humanfriendly 10.0](https://pypi.org/project/humanfriendly/10.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

10進・2進のデータ容量表記をバイトに変換。Python原版の `humanfriendly.parse_size` に対応します。非負の数とB・KB〜PB・KiB〜PiBの略号を受け付けます。大小文字は区別せず、曖昧な単位はbinary指定で切り替えます。上限は2の53乗バイトです。

ワークスペースのルートで起動

```sh
cargo run --locked -p humanfriendly-bytes
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"size":"1.5 MiB","binary":false}' \
  http://127.0.0.1:8189/parse-bytes
```

応答例

```json
1572864
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `humanfriendly_bytes::parse_bytes` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port humanfriendly-bytes` を付けると単体で検証できます。

[humanfriendly 10.0](https://pypi.org/project/humanfriendly/10.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
