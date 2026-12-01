# python-engineio-binary-packet

[English](#english) · [日本語](#日本語)

## English

Encode a binary Engine.IO message. The reference is `engineio.packet.Packet.encode`. Produces the base64 transport form with its b prefix for arbitrary message bytes.

From the workspace root

```sh
cargo run --locked -p python-engineio-binary-packet
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"data":[0,255,128,10]}' \
  http://127.0.0.1:8373/binary-packet
```

Example response

```json
"bAP+ACg=="
```

Use `BIND_ADDR` to set the listen address or call `python_engineio_binary_packet::binary_packet` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port python-engineio-binary-packet` to check this endpoint against Python.

[python-engineio 4.15.1](https://pypi.org/project/python-engineio/4.15.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Engine.IOのバイナリメッセージを符号化。Python原版の `engineio.packet.Packet.encode` に対応します。任意のバイト列を、先頭がbのBase64トランスポート形式に変換します。

ワークスペースのルートで起動

```sh
cargo run --locked -p python-engineio-binary-packet
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"data":[0,255,128,10]}' \
  http://127.0.0.1:8373/binary-packet
```

応答例

```json
"bAP+ACg=="
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `python_engineio_binary_packet::binary_packet` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port python-engineio-binary-packet` を付けると単体で検証できます。

[python-engineio 4.15.1](https://pypi.org/project/python-engineio/4.15.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
