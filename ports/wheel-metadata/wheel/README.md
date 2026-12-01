# wheel-record-hash

[English](#english) · [日本語](#日本語)

## English

Compute a wheel RECORD digest and byte length. The reference is `wheel.wheelfile.WheelFile.writestr`. Hashes one UTF-8 file using the SHA-256 and unpadded URL-safe Base64 encoding used in wheel RECORD entries.

From the workspace root

```sh
cargo run --locked -p wheel-record-hash
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"Hello, wheel!\n"}' \
  http://127.0.0.1:8147/record-hash
```

Example response

```json
["sha256=jvTzTA_-He87wtqrO6v0tx1oPbzeciknG8JGM_vZp9M",14]
```

Use `BIND_ADDR` to set the listen address or call `wheel_record_hash::record_hash` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port wheel-record-hash` to check this endpoint against Python.

[wheel 0.48.0](https://pypi.org/project/wheel/0.48.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

wheelのRECORD用ハッシュとバイト数を計算。Python原版の `wheel.wheelfile.WheelFile.writestr` に対応します。UTF-8ファイルの内容からSHA-256とパディングなしURLセーフBase64でRECORD用の値を算出します。

ワークスペースのルートで起動

```sh
cargo run --locked -p wheel-record-hash
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"Hello, wheel!\n"}' \
  http://127.0.0.1:8147/record-hash
```

応答例

```json
["sha256=jvTzTA_-He87wtqrO6v0tx1oPbzeciknG8JGM_vZp9M",14]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `wheel_record_hash::record_hash` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port wheel-record-hash` を付けると単体で検証できます。

[wheel 0.48.0](https://pypi.org/project/wheel/0.48.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
