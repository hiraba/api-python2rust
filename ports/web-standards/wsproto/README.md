# wsproto-server-frame

[English](#english) · [日本語](#日本語)

## English

Encode a WebSocket server binary frame. The reference is `wsproto.frame_protocol.FrameProtocol.send_data`. Writes a final, unmasked binary message with short, 16-bit or 64-bit payload length.

From the workspace root

```sh
cargo run --locked -p wsproto-server-frame
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"data":[0,42,255]}' \
  http://127.0.0.1:8305/server-frame
```

Example response

```json
[130,3,0,42,255]
```

Use `BIND_ADDR` to set the listen address or call `wsproto_server_frame::server_frame` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port wsproto-server-frame` to check this endpoint against Python.

[wsproto 1.3.2](https://pypi.org/project/wsproto/1.3.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

WebSocketサーバーのフレームを生成。Python原版の `wsproto.frame_protocol.FrameProtocol.send_data` に対応します。マスクなし・最終バイナリフレームを、長さに応じたヘッダーで符号化します。

ワークスペースのルートで起動

```sh
cargo run --locked -p wsproto-server-frame
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"data":[0,42,255]}' \
  http://127.0.0.1:8305/server-frame
```

応答例

```json
[130,3,0,42,255]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `wsproto_server_frame::server_frame` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port wsproto-server-frame` を付けると単体で検証できます。

[wsproto 1.3.2](https://pypi.org/project/wsproto/1.3.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
