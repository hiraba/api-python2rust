# websocket-client-apply-mask

[English](#english) · [日本語](#日本語)

## English

Apply WebSocket payload masking. The reference is `websocket.ABNF.mask`. Applies a four-byte XOR mask to arbitrary frame data.

From the workspace root

```sh
cargo run --locked -p websocket-client-apply-mask
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"key":[1,2,3,4],"data":[65,66,67,68,69]}' \
  http://127.0.0.1:8312/apply-mask
```

Example response

```json
[64,64,64,64,68]
```

Use `BIND_ADDR` to set the listen address or call `websocket_client_apply_mask::apply_mask` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port websocket-client-apply-mask` to check this endpoint against Python.

[websocket-client 1.9.2](https://pypi.org/project/websocket-client/1.9.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

WebSocketのマスクを適用。Python原版の `websocket.ABNF.mask` に対応します。4バイトのマスクキーでフレームのペイロードをXOR変換します。

ワークスペースのルートで起動

```sh
cargo run --locked -p websocket-client-apply-mask
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"key":[1,2,3,4],"data":[65,66,67,68,69]}' \
  http://127.0.0.1:8312/apply-mask
```

応答例

```json
[64,64,64,64,68]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `websocket_client_apply_mask::apply_mask` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port websocket-client-apply-mask` を付けると単体で検証できます。

[websocket-client 1.9.2](https://pypi.org/project/websocket-client/1.9.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
