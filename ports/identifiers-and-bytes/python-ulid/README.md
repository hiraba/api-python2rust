# python-ulid-encode-bytes

[English](#english) · [日本語](#日本語)

## English

Encode 128-bit ULIDs. The reference is `ulid.ULID.from_bytes`. Encodes exactly 16 big-endian bytes using the 26-character Crockford representation.

From the workspace root

```sh
cargo run --locked -p python-ulid-encode-bytes
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"data":[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15]}' \
  http://127.0.0.1:8316/encode-bytes
```

Example response

```json
"00041061050R3GG28A1C60T3GF"
```

Use `BIND_ADDR` to set the listen address or call `python_ulid_encode_bytes::encode_bytes` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port python-ulid-encode-bytes` to check this endpoint against Python.

[python-ulid 4.2.0](https://pypi.org/project/python-ulid/4.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

128ビットULIDを符号化。Python原版の `ulid.ULID.from_bytes` に対応します。16バイトのビッグエンディアン値をCrockford表記の26文字に変換します。

ワークスペースのルートで起動

```sh
cargo run --locked -p python-ulid-encode-bytes
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"data":[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15]}' \
  http://127.0.0.1:8316/encode-bytes
```

応答例

```json
"00041061050R3GG28A1C60T3GF"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `python_ulid_encode_bytes::encode_bytes` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port python-ulid-encode-bytes` を付けると単体で検証できます。

[python-ulid 4.2.0](https://pypi.org/project/python-ulid/4.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
