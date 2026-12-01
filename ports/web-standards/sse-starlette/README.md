# sse-starlette-encode-event

[English](#english) · [日本語](#日本語)

## English

Serialize server-sent events. The reference is `sse_starlette.ServerSentEvent.encode`. Supports event, id, multiline comment and data, and integer retry fields using CRLF delimiters.

From the workspace root

```sh
cargo run --locked -p sse-starlette-encode-event
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"id":"7","event":"message","data":"hello\nworld"}' \
  http://127.0.0.1:8313/encode-event
```

Example response

```json
"id: 7\r\nevent: message\r\ndata: hello\r\ndata: world\r\n\r\n"
```

Use `BIND_ADDR` to set the listen address or call `sse_starlette_encode_event::encode_event` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port sse-starlette-encode-event` to check this endpoint against Python.

[sse-starlette 3.7.1](https://pypi.org/project/sse-starlette/3.7.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Server-Sent Eventsを生成。Python原版の `sse_starlette.ServerSentEvent.encode` に対応します。イベント名、ID、複数行のコメント・データ、再試行間隔に対応し、CRLFで区切ります。

ワークスペースのルートで起動

```sh
cargo run --locked -p sse-starlette-encode-event
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"id":"7","event":"message","data":"hello\nworld"}' \
  http://127.0.0.1:8313/encode-event
```

応答例

```json
"id: 7\r\nevent: message\r\ndata: hello\r\ndata: world\r\n\r\n"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `sse_starlette_encode_event::encode_event` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port sse-starlette-encode-event` を付けると単体で検証できます。

[sse-starlette 3.7.1](https://pypi.org/project/sse-starlette/3.7.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
