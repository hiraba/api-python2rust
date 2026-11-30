# websockets-close

[English](#english) · [日本語](#日本語)

## English

Decode WebSocket closing status and reason. The reference is `websockets.frames.Close.parse`. Accepts a close payload of at most 125 bytes. Checks external status codes and validates UTF-8 reason text. An empty payload returns 1005 and an empty reason.

From the workspace root

```sh
cargo run --locked -p websockets-close
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"payload":[3,232,98,121,101]}' \
  http://127.0.0.1:8126/close-reason
```

Example response

```json
[1000,"bye"]
```

Use `BIND_ADDR` to set the listen address or call `websockets_close::close_reason` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port websockets-close` to check this endpoint against Python.

[websockets 17.4](https://pypi.org/project/websockets/17.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

WebSocketの終了コードと理由を復号。Python原版の `websockets.frames.Close.parse` に対応します。125バイトまでの終了ペイロードを受け取り、送信可能なコードとUTF-8を検証します。空の入力では1005と空の理由を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p websockets-close
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"payload":[3,232,98,121,101]}' \
  http://127.0.0.1:8126/close-reason
```

応答例

```json
[1000,"bye"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `websockets_close::close_reason` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port websockets-close` を付けると単体で検証できます。

[websockets 17.4](https://pypi.org/project/websockets/17.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
